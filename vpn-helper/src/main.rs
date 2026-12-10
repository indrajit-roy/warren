//! The root helper of Warren. launchd or systemd starts it when a client opens the socket. It runs one
//! OpenVPN per connected profile, owns the DNS rule and routes of each tunnel, and exits when idle.
//! In `hook` mode it is what OpenVPN runs when a tunnel is up: it sends the server's routes and DNS.

mod system;

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::{fs::MetadataExt, fs::OpenOptionsExt, fs::PermissionsExt, net::UnixStream};
use std::process::{self, Child, Command, Stdio};
use std::sync::{Arc, Mutex, atomic::AtomicBool, atomic::Ordering};
use std::time::{Duration, Instant};
use std::{collections::HashMap, ffi::c_int, fs, net::Ipv4Addr, path::Path, thread};

use system::*;
use vpn_helper::net::{TAILSCALE_RANGE, overlaps, parse_device, parse_domain};
use vpn_helper::profile::{profile_id, validate};
use vpn_helper::protocol::{Event, ProfileState, Request, Route, SOCKET_PATH, Status, TunnelUp, json_line};

const IDLE_BEFORE_EXIT: Duration = Duration::from_secs(20);
/// Time that tunnels stay up with no client, so the app can restart (an update) with no drop.
const OWNER_GONE_BEFORE_STOP: Duration = Duration::from_secs(10);
/// A profile is about 15 KiB. This stops a client that sends a line with no end.
const MAX_REQUEST_BYTES: u64 = 256 * 1024;

static TERMINATE: AtomicBool = AtomicBool::new(false);

/// One OpenVPN process and what clients see of it.
#[derive(Default)]
struct Tunnel {
    pid: u32,
    state: ProfileState,
    /// The user asked for a disconnect, so the end of the process is not a failure.
    stopping: bool,
    /// The tunnel interface, for example `tun0`. Empty until the tunnel is up.
    device: String,
    routes_added: Vec<Route>,
    /// Why the helper stopped the tunnel itself. It replaces the last OpenVPN log line.
    failure: Option<String>,
}

impl Tunnel {
    fn set_domains(&mut self, domains: Vec<String>) -> Result<(), String> {
        self.state.domains = domains;
        if self.state.status == Status::Connected { set_dns_rule(&self.state, &self.device) } else { Ok(()) }
    }
}

#[derive(Default)]
struct Helper {
    tunnels: Mutex<HashMap<String, Tunnel>>,
    clients: Mutex<Vec<(usize, UnixStream)>>,
}

fn terminate(pid: u32) {
    unsafe { libc::kill(pid as i32, libc::SIGTERM) };
}

/// Stops the OpenVPN processes that an earlier helper left, then removes all DNS rules.
fn clean_up_leftovers() {
    for entry in fs::read_dir(RUN_DIR).into_iter().flatten().flatten() {
        let pid = fs::read_to_string(entry.path()).unwrap_or_default();
        let command = Command::new("/bin/ps").args(["-o", "command=", "-p", pid.trim()]).output();
        // The pid can belong to another program by now, so check what it runs.
        if command.is_ok_and(|out| String::from_utf8_lossy(&out.stdout).starts_with(OPENVPN))
            && let Ok(pid) = pid.trim().parse()
        {
            terminate(pid);
        }
        let _ = fs::remove_file(entry.path());
    }
    remove_all_dns_rules();
}

/// Checks that only root can change a program that the helper runs as root.
fn check_owned_by_root(path: &str) -> Result<(), String> {
    let metadata = fs::metadata(path).map_err(|error| format!("{path}: {error}"))?;
    let is_safe = metadata.uid() == 0 && metadata.mode() & 0o022 == 0;
    is_safe.then_some(()).ok_or_else(|| format!("{path} must belong to root and be writable by root only"))
}

fn last_log_line(id: &str) -> String {
    let log = String::from_utf8_lossy(&fs::read(format!("{LOG_DIR}/{id}.log")).unwrap_or_default()).into_owned();
    let line = log.lines().rev().find(|line| !line.trim().is_empty());
    line.unwrap_or("OpenVPN stopped and wrote no reason").trim().chars().take(200).collect()
}

/// Gives the domains in normal form with no repeats.
fn parse_domains(domains: Vec<String>) -> Result<Vec<String>, String> {
    let mut parsed = Vec::new();
    for domain in domains {
        let domain = parse_domain(&domain)?;
        if !parsed.contains(&domain) {
            parsed.push(domain);
        }
    }
    Ok(parsed)
}

impl Helper {
    fn state(&self) -> Event {
        let tunnels = self.tunnels.lock().unwrap();
        let mut ids: Vec<String> = (fs::read_dir(PROFILE_DIR).into_iter().flatten().flatten())
            .filter_map(|entry| entry.file_name().to_str()?.strip_suffix(".ovpn").map(str::to_owned))
            .collect();
        ids.sort();
        let state = |id: String| tunnels.get(&id).map_or_else(|| ProfileState::off(id), |t| t.state.clone());
        Event::State { profiles: ids.into_iter().map(state).collect() }
    }

    fn broadcast(&self) {
        let line = json_line(&self.state());
        self.clients.lock().unwrap().retain_mut(|(_, client)| client.write_all(line.as_bytes()).is_ok());
    }

    /// Does what one request asks. `from_root` is true when the sender runs as root.
    fn handle(self: &Arc<Self>, request: Request, from_root: bool) -> Result<(), String> {
        match request {
            Request::Status => Ok(()),
            Request::Import { name, config } => self.import(&name, &config),
            Request::Remove { profile } => self.remove(&profile),
            Request::Connect { profile, domains } => self.connect(&profile, domains),
            Request::Disconnect { profile } => self.disconnect(&profile),
            Request::SetDomains { profile, domains } => {
                let (id, domains) = (profile_id(&profile)?, parse_domains(domains)?);
                self.tunnels.lock().unwrap().get_mut(&id).map_or(Ok(()), |tunnel| tunnel.set_domains(domains))
            }
            Request::HookUp(up) if from_root => self.tunnel_is_up(up),
            Request::HookUp(_) => Err("only the helper's own hook can send this".to_owned()),
        }
    }

    /// Checks a profile and saves it where only root can read it, because it has a private key.
    fn import(&self, name: &str, config: &str) -> Result<(), String> {
        let id = profile_id(name)?;
        validate(config)?;
        if self.tunnels.lock().unwrap().contains_key(&id) {
            return Err(format!("disconnect {id} before you import it again"));
        }
        let path = format!("{PROFILE_DIR}/{id}.ovpn");
        let file = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(path);
        file.and_then(|mut file| file.write_all(config.as_bytes()))
            .map_err(|error| format!("could not save the profile: {error}"))
    }

    fn remove(&self, profile: &str) -> Result<(), String> {
        let id = profile_id(profile)?;
        let mut tunnels = self.tunnels.lock().unwrap();
        if tunnels.get(&id).is_some_and(|tunnel| tunnel.state.status.is_active()) {
            return Err(format!("disconnect {id} before you remove it"));
        }
        let removed = fs::remove_file(format!("{PROFILE_DIR}/{id}.ovpn"));
        removed.map_err(|error| format!("could not remove the profile {id}: {error}"))?;
        tunnels.remove(&id);
        Ok(())
    }

    /// Starts OpenVPN for a profile. For a profile that already runs, it only updates the domains.
    fn connect(self: &Arc<Self>, profile: &str, domains: Vec<String>) -> Result<(), String> {
        let (id, domains) = (profile_id(profile)?, parse_domains(domains)?);
        let config = format!("{PROFILE_DIR}/{id}.ovpn");
        if !Path::new(&config).is_file() {
            return Err(format!("there is no profile named {id}"));
        }
        check_owned_by_root(OPENVPN)?;
        check_dns_ready()?;
        let system_args = openvpn_system_args()?;

        let mut tunnels = self.tunnels.lock().unwrap();
        if let Some(tunnel) = tunnels.get_mut(&id).filter(|tunnel| tunnel.state.status.is_active()) {
            return tunnel.set_domains(domains);
        }
        let io_error = |error: std::io::Error| format!("could not start OpenVPN: {error}");
        let log = fs::File::create(format!("{LOG_DIR}/{id}.log")).map_err(io_error)?;
        let hook = format!("{} hook", std::env::current_exe().map_err(io_error)?.display());
        // The helper owns DNS and routes. OpenVPN must not change them or send all traffic to the tunnel.
        #[rustfmt::skip]
        let child = Command::new(OPENVPN)
            .args(["--config", &config, "--verb", "3", "--pull-filter", "ignore", "redirect-gateway", "--route-noexec",
                "--script-security", "2", "--route-up", &hook, "--setenv", "CP_PROFILE", &id])
            .args(system_args)
            .stdin(Stdio::null()).stdout(log.try_clone().map_err(io_error)?).stderr(log)
            .spawn().map_err(io_error)?;
        let _ = fs::write(format!("{RUN_DIR}/{id}.pid"), child.id().to_string());
        let state = ProfileState { status: Status::Connecting, domains, ..ProfileState::off(id.clone()) };
        tunnels.insert(id.clone(), Tunnel { pid: child.id(), state, ..Tunnel::default() });
        let helper = Arc::clone(self);
        thread::spawn(move || helper.wait_for_end(id, child));
        Ok(())
    }

    fn wait_for_end(&self, id: String, mut child: Child) {
        let _ = child.wait();
        let mut tunnels = self.tunnels.lock().unwrap();
        // A newer tunnel for the same profile has another pid, and this end is not about it.
        if let Some(tunnel) = tunnels.get_mut(&id).filter(|tunnel| tunnel.pid == child.id()) {
            // The routes go away with the interface. The DNS rule does on Linux, not on macOS.
            remove_dns_rule(&id, &tunnel.device);
            let _ = fs::remove_file(format!("{RUN_DIR}/{id}.pid"));
            if tunnel.stopping {
                tunnels.remove(&id);
            } else {
                let reason = tunnel.failure.take().unwrap_or_else(|| last_log_line(&id));
                tunnel.state.status = Status::Failed { reason };
                tunnel.state.dns_servers.clear();
            }
        }
        drop(tunnels);
        self.broadcast();
    }

    /// Stops the tunnel of a profile. `wait_for_end` does the cleanup when the process is gone.
    fn disconnect(&self, profile: &str) -> Result<(), String> {
        let id = profile_id(profile)?;
        let mut tunnels = self.tunnels.lock().unwrap();
        match tunnels.get_mut(&id) {
            Some(tunnel) if tunnel.state.status.is_active() => {
                tunnel.stopping = true;
                terminate(tunnel.pid);
            }
            // A failed tunnel has no process. Disconnect only clears the failure.
            Some(_) => drop(tunnels.remove(&id)),
            None => {}
        }
        Ok(())
    }

    /// Adds the routes and DNS rule of a tunnel that came up. OpenVPN runs the hook again after each
    /// reconnect, so each step is safe to repeat.
    fn tunnel_is_up(&self, TunnelUp { profile, device, gateway, routes, dns }: TunnelUp) -> Result<(), String> {
        let device = if device.is_empty() { device } else { parse_device(&device)? };
        let mut tunnels = self.tunnels.lock().unwrap();
        let tunnel = (tunnels.get_mut(&profile).filter(|tunnel| !tunnel.stopping))
            .ok_or_else(|| format!("no tunnel runs for {profile}"))?;
        // A reconnect can make a new interface. The rule of the old one went away with it.
        tunnel.device = device;
        tunnel.state.skipped_routes.clear();
        for route in routes {
            let added = if overlaps(route, TAILSCALE_RANGE) {
                Err("it overlaps the Tailscale range".to_owned())
            } else {
                add_route(route, gateway, &tunnel.device)
            };
            let is_known = tunnel.routes_added.contains(&route);
            match added {
                Ok(()) if !is_known => tunnel.routes_added.push(route),
                // A reconnect that keeps the interface also keeps our route.
                Err(reason) if !(is_known && reason.contains("File exists")) => {
                    tunnel.state.skipped_routes.push(format!("{} mask {}: {reason}", route.network, route.netmask));
                }
                _ => {}
            }
        }
        // A server can also send a public DNS server such as 8.8.8.8. Company names go to private ones only.
        tunnel.state.dns_servers = dns.into_iter().filter(Ipv4Addr::is_private).collect();
        match set_dns_rule(&tunnel.state, &tunnel.device) {
            Ok(()) => tunnel.state.status = Status::Connected,
            // Without its DNS rule, company names go to the wrong server. Stop the tunnel rather than
            // show "Connected"; `wait_for_end` shows the failure when OpenVPN is gone.
            Err(reason) => {
                tunnel.failure = Some(reason);
                terminate(tunnel.pid);
            }
        }
        Ok(())
    }

    fn shut_down(&self) -> ! {
        self.tunnels.lock().unwrap().values().for_each(|tunnel| terminate(tunnel.pid));
        thread::sleep(Duration::from_secs(1));
        clean_up_leftovers();
        process::exit(0);
    }

    fn serve(self: &Arc<Self>, client_id: usize, mut stream: UnixStream, from_root: bool) {
        let Ok(input) = stream.try_clone() else { return };
        let (mut reader, mut line) = (BufReader::new(input), String::new());
        while reader.by_ref().take(MAX_REQUEST_BYTES).read_line(&mut line).is_ok() && line.ends_with('\n') {
            let request = serde_json::from_str::<Request>(&line);
            line.clear();
            let is_hook = matches!(request, Ok(Request::HookUp(_)));
            let result = request
                .map_err(|error| format!("the request is not valid: {error}"))
                .and_then(|request| self.handle(request, from_root));
            if let Err(message) = result {
                let _ = stream.write_all(json_line(&Event::Error { message }).as_bytes());
                continue;
            }
            if is_hook {
                let _ = stream.write_all(json_line(&Event::Ok).as_bytes());
            }
            self.broadcast();
        }
        self.clients.lock().unwrap().retain(|(id, _)| *id != client_id);
    }

    /// Ends the helper on SIGTERM, when the app is gone with tunnels up, or when it is idle.
    fn watch(&self) {
        let (mut busy_at, mut owned_at) = (Instant::now(), Instant::now());
        loop {
            thread::sleep(Duration::from_secs(1));
            let has_tunnel = !self.tunnels.lock().unwrap().is_empty();
            let has_client = !self.clients.lock().unwrap().is_empty();
            owned_at = if has_client || !has_tunnel { Instant::now() } else { owned_at };
            busy_at = if has_client || has_tunnel { Instant::now() } else { busy_at };
            // The app owns the tunnels: stop them when it is gone (a crash, a force quit).
            if TERMINATE.load(Ordering::Relaxed) || owned_at.elapsed() > OWNER_GONE_BEFORE_STOP {
                self.shut_down();
            }
            // launchd or systemd keeps the socket and starts the helper again for the next client.
            if busy_at.elapsed() > IDLE_BEFORE_EXIT {
                process::exit(0);
            }
        }
    }
}

fn run_helper() -> Result<(), String> {
    if unsafe { libc::geteuid() } != 0 {
        return Err("the helper must run as root".to_owned());
    }
    let io_error = |error: std::io::Error| error.to_string();
    [RUN_DIR, LOG_DIR, PROFILE_DIR].into_iter().try_for_each(fs::create_dir_all).map_err(io_error)?;
    fs::set_permissions(PROFILE_DIR, fs::Permissions::from_mode(0o700)).map_err(io_error)?;
    extern "C" fn on_terminate(_signal: c_int) {
        TERMINATE.store(true, Ordering::Relaxed);
    }
    unsafe { libc::signal(libc::SIGTERM, on_terminate as extern "C" fn(c_int) as usize) };

    clean_up_leftovers();
    let listener = listener().map_err(io_error)?;
    let helper = Arc::new(Helper::default());
    let watcher = Arc::clone(&helper);
    thread::spawn(move || watcher.watch());
    for (client_id, stream) in listener.incoming().flatten().enumerate() {
        // Only the user at the screen may control the VPN. Root is the helper's own hook.
        let is_allowed = |&user: &u32| user == 0 || Some(user) == console_user();
        let Some(user) = peer_user(&stream).filter(is_allowed) else { continue };
        let Ok(for_broadcast) = stream.try_clone() else { continue };
        helper.clients.lock().unwrap().push((client_id, for_broadcast));
        let helper = Arc::clone(&helper);
        thread::spawn(move || helper.serve(client_id, stream, user == 0));
    }
    Ok(())
}

/// Hook mode: OpenVPN runs this as root when a tunnel is up. It sends the routes and DNS servers from
/// its environment to the helper.
fn run_hook() -> Result<(), String> {
    let variable = |name: &str| std::env::var(name).ok();
    let numbered = |prefix: &'static str| (1..).map_while(move |index| variable(&format!("{prefix}{index}")));
    let address = |text: String| text.parse::<Ipv4Addr>().map_err(|_| format!("{text} is not an address"));
    let mut routes = Vec::new();
    for (index, network) in numbered("route_network_").enumerate() {
        let netmask = variable(&format!("route_netmask_{}", index + 1)).unwrap_or("255.255.255.255".into());
        routes.push(Route { network: address(network)?, netmask: address(netmask)? });
    }
    let request = Request::HookUp(TunnelUp {
        profile: variable("CP_PROFILE").ok_or("CP_PROFILE is not set")?,
        device: variable("dev").unwrap_or_default(),
        gateway: address(variable("route_vpn_gateway").ok_or("route_vpn_gateway is not set")?)?,
        routes,
        dns: numbered("foreign_option_")
            .filter_map(|option| option.strip_prefix("dhcp-option DNS ")?.parse().ok())
            .collect(),
    });

    let io_error = |error: std::io::Error| format!("could not reach the helper: {error}");
    let mut stream = UnixStream::connect(SOCKET_PATH).map_err(io_error)?;
    stream.write_all(json_line(&request).as_bytes()).map_err(io_error)?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer).map_err(io_error)?;
    match serde_json::from_str(&answer) {
        Ok(Event::Error { message }) => Err(message),
        _ => Ok(()),
    }
}

fn main() {
    let result = if std::env::args().nth(1).as_deref() == Some("hook") { run_hook() } else { run_helper() };
    if let Err(message) = result {
        eprintln!("warren-vpnd: {message}");
        process::exit(1);
    }
}
