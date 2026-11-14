//! The root helper of Control Plane.
//!
//! launchd starts it when a client opens the socket. It runs one OpenVPN process for each connected
//! profile, and it owns the DNS rule and the routes of each tunnel. It stops when no tunnel is up
//! and no client is connected.
//!
//! The same program in `hook` mode is what OpenVPN calls when a tunnel is up. The hook reads what
//! the VPN server sent and gives it to the helper.

use std::{
    collections::HashMap,
    ffi::{c_char, c_int},
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::Ipv4Addr,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{
            fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
            net::{UnixListener, UnixStream},
        },
    },
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use vpn_helper::{
    net::{TAILSCALE_RANGE, overlaps, parse_domain},
    profile::{profile_id, validate},
    protocol::{Event, ProfileState, Request, Route, SOCKET_PATH, Status},
};

const OPENVPN: &str = "/Library/Application Support/ControlPlane/bin/openvpn";
const PROFILE_DIR: &str = "/Library/Application Support/ControlPlane/profiles";
const RUN_DIR: &str = "/var/run/control-plane-vpn";
const LOG_DIR: &str = "/var/log/control-plane-vpn";
const DNS_KEY_PREFIX: &str = "State:/Network/Service/control-plane-";
const IDLE_BEFORE_EXIT: Duration = Duration::from_secs(20);
/// Time that tunnels stay up with no client. It lets the app start again (an update) with no drop.
const OWNER_GONE_BEFORE_STOP: Duration = Duration::from_secs(10);
/// A profile is about 15 KiB. This limit stops a client that sends a line with no end.
const MAX_REQUEST_BYTES: u64 = 256 * 1024;

static TERMINATE: AtomicBool = AtomicBool::new(false);

/// One running OpenVPN process and the system settings that the helper made for it.
struct Tunnel {
    pid: u32,
    status: Status,
    /// True after the user asked for a disconnect, so the end of the process is not a failure.
    stopping: bool,
    domains: Vec<String>,
    dns_servers: Vec<Ipv4Addr>,
    routes_added: Vec<Route>,
    skipped_routes: Vec<String>,
}

struct Helper {
    tunnels: Mutex<HashMap<String, Tunnel>>,
    clients: Mutex<Vec<(u64, UnixStream)>>,
}

/// Runs `scutil` with a list of commands and gives its output.
/// Only checked values go into `commands`: profile ids, parsed domains and typed addresses.
fn run_scutil(commands: &str) -> std::io::Result<String> {
    let mut scutil = Command::new("/usr/sbin/scutil")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(mut input) = scutil.stdin.take() {
        input.write_all(commands.as_bytes())?;
    }
    Ok(String::from_utf8_lossy(&scutil.wait_with_output()?.stdout).into_owned())
}

/// Removes the DNS rule of a profile. It is safe to call when there is no rule.
fn remove_dns_rule(profile: &str) {
    let _ = run_scutil(&format!("remove {DNS_KEY_PREFIX}{profile}/DNS\n"));
}

/// Makes the rule "names that end in one of `domains` go to `servers`" for a profile.
/// With no server or no domain there is nothing to rule, so it removes the rule.
fn set_dns_rule(profile: &str, servers: &[Ipv4Addr], domains: &[String]) {
    if servers.is_empty() || domains.is_empty() {
        return remove_dns_rule(profile);
    }
    let servers: Vec<String> = servers.iter().map(Ipv4Addr::to_string).collect();
    let commands = format!(
        "d.init\nd.add ServerAddresses * {}\nd.add SupplementalMatchDomains * {}\nset {DNS_KEY_PREFIX}{profile}/DNS\n",
        servers.join(" "),
        domains.join(" "),
    );
    if let Err(error) = run_scutil(&commands) {
        eprintln!("could not set the DNS rule of {profile}: {error}");
    }
}

/// Removes each DNS rule that a helper made, also one that an earlier helper left.
fn remove_all_dns_rules() {
    let listing = run_scutil(&format!("list {DNS_KEY_PREFIX}.*/DNS\n")).unwrap_or_default();
    for key in listing
        .split_whitespace()
        .filter(|word| word.starts_with(DNS_KEY_PREFIX))
    {
        let _ = run_scutil(&format!("remove {key}\n"));
    }
}

/// Sends the traffic for one network through the tunnel.
fn add_route(route: Route, gateway: Ipv4Addr) -> Result<(), String> {
    let output = Command::new("/sbin/route")
        .args(["-n", "add", "-net"])
        .arg(route.network.to_string())
        .arg("-netmask")
        .arg(route.netmask.to_string())
        .arg(gateway.to_string())
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        let reason = String::from_utf8_lossy(&output.stderr);
        Err(reason
            .lines()
            .last()
            .unwrap_or("route add failed")
            .trim()
            .to_owned())
    }
}

/// Stops the OpenVPN processes that an earlier helper left, then removes all DNS rules.
fn clean_up_leftovers() {
    for entry in fs::read_dir(RUN_DIR).into_iter().flatten().flatten() {
        let pid = fs::read_to_string(entry.path()).unwrap_or_default();
        let command = Command::new("/bin/ps")
            .args(["-o", "command=", "-p", pid.trim()])
            .output();
        // The process id can belong to another program by now, so check what it runs.
        if command.is_ok_and(|out| String::from_utf8_lossy(&out.stdout).starts_with(OPENVPN)) {
            if let Ok(pid) = pid.trim().parse::<i32>() {
                unsafe { libc::kill(pid, libc::SIGTERM) };
            }
        }
        let _ = fs::remove_file(entry.path());
    }
    remove_all_dns_rules();
}

/// Checks that only root can change the program that the helper is about to run as root.
fn check_owned_by_root(path: &str) -> Result<(), String> {
    let metadata = fs::metadata(path).map_err(|error| format!("{path}: {error}"))?;
    if metadata.uid() == 0 && metadata.mode() & 0o022 == 0 {
        Ok(())
    } else {
        Err(format!(
            "{path} must belong to root and be writable by root only"
        ))
    }
}

fn profile_path(id: &str) -> PathBuf {
    PathBuf::from(PROFILE_DIR).join(format!("{id}.ovpn"))
}

fn pid_path(id: &str) -> PathBuf {
    PathBuf::from(RUN_DIR).join(format!("{id}.pid"))
}

fn log_path(id: &str) -> PathBuf {
    PathBuf::from(LOG_DIR).join(format!("{id}.log"))
}

/// Gives the last line that OpenVPN wrote for a profile, as the reason for a failure.
fn last_log_line(id: &str) -> String {
    let log = fs::read(log_path(id)).unwrap_or_default();
    let line = String::from_utf8_lossy(&log)
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("OpenVPN stopped and wrote no reason")
        .trim()
        .to_owned();
    line.chars().take(200).collect()
}

/// Checks each domain and gives the list in normal form with no repeats.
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
    /// Gives the state of each saved profile.
    fn state(&self) -> Event {
        let tunnels = self.tunnels.lock().unwrap();
        let mut ids: Vec<String> = fs::read_dir(PROFILE_DIR)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                entry
                    .file_name()
                    .to_str()?
                    .strip_suffix(".ovpn")
                    .map(str::to_owned)
            })
            .collect();
        ids.sort();
        let profiles = ids
            .into_iter()
            .map(|id| match tunnels.get(&id) {
                Some(tunnel) => ProfileState {
                    status: tunnel.status.clone(),
                    dns_servers: tunnel.dns_servers.clone(),
                    domains: tunnel.domains.clone(),
                    skipped_routes: tunnel.skipped_routes.clone(),
                    id,
                },
                None => ProfileState {
                    id,
                    status: Status::Off,
                    dns_servers: Vec::new(),
                    domains: Vec::new(),
                    skipped_routes: Vec::new(),
                },
            })
            .collect();
        Event::State { profiles }
    }

    /// Sends the current state to each connected client.
    fn broadcast(&self) {
        let line = event_line(&self.state());
        self.clients
            .lock()
            .unwrap()
            .retain_mut(|(_, client)| client.write_all(line.as_bytes()).is_ok());
    }

    /// Does what one request asks. `from_root` is true when the sender runs as root.
    fn handle(self: &Arc<Self>, request: Request, from_root: bool) -> Result<(), String> {
        match request {
            Request::Status => Ok(()),
            Request::Import { name, config } => self.import(&name, &config),
            Request::Remove { profile } => self.remove(&profile),
            Request::Connect { profile, domains } => self.connect(&profile, domains),
            Request::Disconnect { profile } => self.disconnect(&profile),
            Request::SetDomains { profile, domains } => self.set_domains(&profile, domains),
            Request::HookUp {
                profile,
                gateway,
                routes,
                dns,
            } => {
                if !from_root {
                    return Err("only the helper's own hook can send this".to_owned());
                }
                self.tunnel_is_up(&profile, gateway, routes, dns)
            }
        }
    }

    /// Checks a profile and saves it where only root can read it, because it has a private key.
    fn import(&self, name: &str, config: &str) -> Result<(), String> {
        let id = profile_id(name)?;
        validate(config)?;
        if self.tunnels.lock().unwrap().contains_key(&id) {
            return Err(format!("disconnect {id} before you import it again"));
        }
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(profile_path(&id))
            .and_then(|mut file| file.write_all(config.as_bytes()))
            .map_err(|error| format!("could not save the profile: {error}"))
    }

    /// Deletes a saved profile and clears its failure, if it has one.
    fn remove(&self, profile: &str) -> Result<(), String> {
        let id = profile_id(profile)?;
        let mut tunnels = self.tunnels.lock().unwrap();
        if tunnels
            .get(&id)
            .is_some_and(|tunnel| tunnel.status.is_active())
        {
            return Err(format!("disconnect {id} before you remove it"));
        }
        fs::remove_file(profile_path(&id))
            .map_err(|error| format!("could not remove the profile {id}: {error}"))?;
        tunnels.remove(&id);
        Ok(())
    }

    /// Starts OpenVPN for a profile. For a profile that already runs, it only updates the domains.
    fn connect(self: &Arc<Self>, profile: &str, domains: Vec<String>) -> Result<(), String> {
        let id = profile_id(profile)?;
        let domains = parse_domains(domains)?;
        if !profile_path(&id).is_file() {
            return Err(format!("there is no profile named {id}"));
        }
        check_owned_by_root(OPENVPN)?;

        let mut tunnels = self.tunnels.lock().unwrap();
        if let Some(tunnel) = tunnels
            .get_mut(&id)
            .filter(|tunnel| tunnel.status.is_active())
        {
            tunnel.domains = domains;
            if tunnel.status == Status::Connected {
                set_dns_rule(&id, &tunnel.dns_servers, &tunnel.domains);
            }
            return Ok(());
        }

        let io_error = |error: std::io::Error| format!("could not start OpenVPN: {error}");
        let log = fs::File::create(log_path(&id)).map_err(io_error)?;
        let hook = std::env::current_exe().map_err(io_error)?;
        let child = Command::new(OPENVPN)
            .arg("--config")
            .arg(profile_path(&id))
            .args(["--verb", "3"])
            // The helper owns DNS and routes. OpenVPN must not change them, and it must never
            // send all traffic through the tunnel.
            .args(["--pull-filter", "ignore", "redirect-gateway"])
            .args(["--dns-updown", "disable"])
            .args(["--route-noexec", "--script-security", "2"])
            .arg("--route-up")
            .arg(format!("{} hook", hook.display()))
            .args(["--setenv", "CP_PROFILE", &id])
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(io_error)?)
            .stderr(log)
            .spawn()
            .map_err(io_error)?;
        let _ = fs::write(pid_path(&id), child.id().to_string());
        tunnels.insert(
            id.clone(),
            Tunnel {
                pid: child.id(),
                status: Status::Connecting,
                stopping: false,
                domains,
                dns_servers: Vec::new(),
                routes_added: Vec::new(),
                skipped_routes: Vec::new(),
            },
        );
        drop(tunnels);

        let helper = Arc::clone(self);
        thread::spawn(move || helper.wait_for_end(id, child));
        Ok(())
    }

    /// Waits until an OpenVPN process ends, then removes what the helper made for it.
    fn wait_for_end(&self, id: String, mut child: Child) {
        let _ = child.wait();
        let mut tunnels = self.tunnels.lock().unwrap();
        // A newer tunnel for the same profile has another process id, and this end is not about it.
        if tunnels
            .get(&id)
            .is_some_and(|tunnel| tunnel.pid == child.id())
        {
            // The routes go away with the tunnel interface. The DNS rule does not.
            remove_dns_rule(&id);
            let _ = fs::remove_file(pid_path(&id));
            if tunnels[&id].stopping {
                tunnels.remove(&id);
            } else if let Some(tunnel) = tunnels.get_mut(&id) {
                tunnel.status = Status::Failed {
                    reason: last_log_line(&id),
                };
                tunnel.dns_servers.clear();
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
            Some(tunnel) if tunnel.status.is_active() => {
                tunnel.stopping = true;
                unsafe { libc::kill(tunnel.pid as i32, libc::SIGTERM) };
            }
            // A failed tunnel has no process. Disconnect only clears the failure.
            Some(_) => {
                tunnels.remove(&id);
            }
            None => {}
        }
        Ok(())
    }

    /// Changes the domain list of a tunnel. A connected tunnel gets a new DNS rule at once.
    fn set_domains(&self, profile: &str, domains: Vec<String>) -> Result<(), String> {
        let id = profile_id(profile)?;
        let domains = parse_domains(domains)?;
        if let Some(tunnel) = self.tunnels.lock().unwrap().get_mut(&id) {
            tunnel.domains = domains;
            if tunnel.status == Status::Connected {
                set_dns_rule(&id, &tunnel.dns_servers, &tunnel.domains);
            }
        }
        Ok(())
    }

    /// Adds the routes and the DNS rule of a tunnel that came up.
    /// OpenVPN calls the hook again after each reconnect, so each step is safe to repeat.
    fn tunnel_is_up(
        &self,
        profile: &str,
        gateway: Ipv4Addr,
        routes: Vec<Route>,
        dns: Vec<Ipv4Addr>,
    ) -> Result<(), String> {
        let mut tunnels = self.tunnels.lock().unwrap();
        let tunnel = tunnels
            .get_mut(profile)
            .filter(|tunnel| !tunnel.stopping)
            .ok_or_else(|| format!("no tunnel runs for {profile}"))?;

        tunnel.skipped_routes.clear();
        for route in routes {
            let name = format!("{} mask {}", route.network, route.netmask);
            if overlaps(route, TAILSCALE_RANGE) {
                tunnel
                    .skipped_routes
                    .push(format!("{name}: it overlaps the Tailscale range"));
                continue;
            }
            match add_route(route, gateway) {
                Ok(()) => {
                    if !tunnel.routes_added.contains(&route) {
                        tunnel.routes_added.push(route);
                    }
                }
                // A reconnect can keep the tunnel interface, and then our route is still there.
                // It can also make a new interface, and then the route is gone and the add works.
                Err(reason)
                    if reason.contains("File exists") && tunnel.routes_added.contains(&route) => {}
                Err(reason) => tunnel.skipped_routes.push(format!("{name}: {reason}")),
            }
        }
        // A VPN server can also send a public DNS server such as 8.8.8.8. Company names must go
        // to the company server only.
        tunnel.dns_servers = dns.into_iter().filter(Ipv4Addr::is_private).collect();
        set_dns_rule(profile, &tunnel.dns_servers, &tunnel.domains);
        tunnel.status = Status::Connected;
        Ok(())
    }

    /// Stops all tunnels, removes all DNS rules and ends the helper.
    fn shut_down(&self) -> ! {
        for tunnel in self.tunnels.lock().unwrap().values() {
            unsafe { libc::kill(tunnel.pid as i32, libc::SIGTERM) };
        }
        thread::sleep(Duration::from_secs(1));
        clean_up_leftovers();
        std::process::exit(0);
    }

    /// Reads the requests of one client until it disconnects.
    fn serve(self: &Arc<Self>, client_id: u64, mut stream: UnixStream, from_root: bool) {
        let Ok(input) = stream.try_clone() else {
            return;
        };
        let mut reader = BufReader::new(input);
        loop {
            let mut line = String::new();
            match reader.by_ref().take(MAX_REQUEST_BYTES).read_line(&mut line) {
                Ok(length) if length > 0 && line.ends_with('\n') => {}
                _ => break,
            }
            let request = serde_json::from_str::<Request>(&line);
            let is_hook = matches!(request, Ok(Request::HookUp { .. }));
            let result = request
                .map_err(|error| format!("the request is not valid: {error}"))
                .and_then(|request| self.handle(request, from_root));
            match result {
                Ok(()) => {
                    if is_hook {
                        let _ = stream.write_all(event_line(&Event::Ok).as_bytes());
                    }
                    self.broadcast();
                }
                Err(message) => {
                    let _ = stream.write_all(event_line(&Event::Error { message }).as_bytes());
                }
            }
        }
        self.clients
            .lock()
            .unwrap()
            .retain(|(id, _)| *id != client_id);
    }
}

/// Gives an event as one line of JSON.
fn event_line(event: &Event) -> String {
    let mut line = serde_json::to_string(event).expect("events have only strings and lists");
    line.push('\n');
    line
}

/// Gives the user id of the process on the other end of a socket.
fn peer_user(stream: &UnixStream) -> Option<u32> {
    let (mut user, mut group) = (0, 0);
    let result = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut user, &mut group) };
    (result == 0).then_some(user)
}

/// Gives the socket that launchd made for the helper.
/// When the helper was not started by launchd (a test run by hand), it makes the socket itself.
fn listener() -> std::io::Result<UnixListener> {
    unsafe extern "C" {
        fn launch_activate_socket(
            name: *const c_char,
            fds: *mut *mut c_int,
            count: *mut usize,
        ) -> c_int;
    }
    let (mut fds, mut count) = (std::ptr::null_mut(), 0);
    let result = unsafe { launch_activate_socket(c"Listener".as_ptr(), &mut fds, &mut count) };
    if result == 0 && count > 0 {
        let listener = unsafe { UnixListener::from_raw_fd(*fds) };
        unsafe { libc::free(fds.cast()) };
        return Ok(listener);
    }
    let _ = fs::remove_file(SOCKET_PATH);
    let listener = UnixListener::bind(SOCKET_PATH)?;
    fs::set_permissions(SOCKET_PATH, fs::Permissions::from_mode(0o666))?;
    Ok(listener)
}

/// Runs the helper until it is idle or launchd stops it.
fn run_helper() -> Result<(), String> {
    if unsafe { libc::geteuid() } != 0 {
        return Err("the helper must run as root".to_owned());
    }
    let io_error = |error: std::io::Error| error.to_string();
    for dir in [RUN_DIR, LOG_DIR] {
        fs::create_dir_all(dir).map_err(io_error)?;
    }
    fs::create_dir_all(PROFILE_DIR).map_err(io_error)?;
    fs::set_permissions(PROFILE_DIR, fs::Permissions::from_mode(0o700)).map_err(io_error)?;

    extern "C" fn on_terminate(_signal: c_int) {
        TERMINATE.store(true, Ordering::Relaxed);
    }
    unsafe { libc::signal(libc::SIGTERM, on_terminate as extern "C" fn(c_int) as usize) };

    clean_up_leftovers();
    let listener = listener().map_err(io_error)?;
    let helper = Arc::new(Helper {
        tunnels: Mutex::new(HashMap::new()),
        clients: Mutex::new(Vec::new()),
    });

    let watcher = Arc::clone(&helper);
    thread::spawn(move || {
        let mut busy_at = Instant::now();
        let mut owned_at = Instant::now();
        loop {
            thread::sleep(Duration::from_secs(1));
            if TERMINATE.load(Ordering::Relaxed) {
                watcher.shut_down();
            }
            let has_tunnel = !watcher.tunnels.lock().unwrap().is_empty();
            let has_client = !watcher.clients.lock().unwrap().is_empty();
            // The app owns the tunnels. When the app is gone (a crash, a force quit), stop them.
            if has_client || !has_tunnel {
                owned_at = Instant::now();
            } else if owned_at.elapsed() > OWNER_GONE_BEFORE_STOP {
                watcher.shut_down();
            }
            let is_busy = has_tunnel || has_client;
            if is_busy {
                busy_at = Instant::now();
            } else if busy_at.elapsed() > IDLE_BEFORE_EXIT {
                // launchd keeps the socket and starts the helper again for the next client.
                std::process::exit(0);
            }
        }
    });

    for (client_id, stream) in listener.incoming().flatten().enumerate() {
        // Only the user at the screen may control the VPN. Root is the helper's own hook.
        let console_user = fs::metadata("/dev/console")
            .map(|console| console.uid())
            .ok();
        let Some(user) =
            peer_user(&stream).filter(|user| *user == 0 || Some(*user) == console_user)
        else {
            continue;
        };
        let Ok(for_broadcast) = stream.try_clone() else {
            continue;
        };
        helper
            .clients
            .lock()
            .unwrap()
            .push((client_id as u64, for_broadcast));
        let helper = Arc::clone(&helper);
        thread::spawn(move || helper.serve(client_id as u64, stream, user == 0));
    }
    Ok(())
}

/// Hook mode. OpenVPN runs this as root when a tunnel is up, and gives the details in the
/// environment. The hook sends them to the helper, which adds the routes and the DNS rule.
fn run_hook() -> Result<(), String> {
    let variable = |name: &str| std::env::var(name).ok();
    let numbered = |prefix: &str| {
        let prefix = prefix.to_owned();
        (1..).map_while(move |index| std::env::var(format!("{prefix}{index}")).ok())
    };
    let address = |text: String| {
        text.parse::<Ipv4Addr>()
            .map_err(|_| format!("{text} is not an address"))
    };

    let mut routes = Vec::new();
    for (index, network) in numbered("route_network_").enumerate() {
        let netmask = variable(&format!("route_netmask_{}", index + 1));
        routes.push(Route {
            network: address(network)?,
            netmask: address(netmask.unwrap_or_else(|| "255.255.255.255".to_owned()))?,
        });
    }
    let request = Request::HookUp {
        profile: variable("CP_PROFILE").ok_or("CP_PROFILE is not set")?,
        gateway: address(variable("route_vpn_gateway").ok_or("route_vpn_gateway is not set")?)?,
        routes,
        dns: numbered("foreign_option_")
            .filter_map(|option| option.strip_prefix("dhcp-option DNS ")?.parse().ok())
            .collect(),
    };

    let io_error = |error: std::io::Error| format!("could not reach the helper: {error}");
    let mut stream = UnixStream::connect(SOCKET_PATH).map_err(io_error)?;
    let mut line = serde_json::to_string(&request).map_err(|error| error.to_string())?;
    line.push('\n');
    stream.write_all(line.as_bytes()).map_err(io_error)?;
    let mut answer = String::new();
    BufReader::new(stream)
        .read_line(&mut answer)
        .map_err(io_error)?;
    match serde_json::from_str(&answer) {
        Ok(Event::Error { message }) => Err(message),
        _ => Ok(()),
    }
}

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        Some("hook") => run_hook(),
        _ => run_helper(),
    };
    if let Err(message) = result {
        eprintln!("control-plane-vpnd: {message}");
        std::process::exit(1);
    }
}
