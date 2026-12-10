//! macOS: launchd starts the helper, `scutil` holds the DNS rules and `route` adds the routes.

use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::{fs::MetadataExt, net::UnixListener, net::UnixStream};
use std::process::{Command, Stdio};
use std::{ffi::c_char, ffi::c_int, fs, io::Write, net::Ipv4Addr};

use super::{bind_socket, run_cmd};
use vpn_helper::protocol::{ProfileState, Route};

pub const OPENVPN: &str = "/Library/Application Support/Warren/bin/openvpn";
pub const PROFILE_DIR: &str = "/Library/Application Support/Warren/profiles";
pub const RUN_DIR: &str = "/var/run/warren-vpn";
pub const LOG_DIR: &str = "/var/log/warren-vpn";
const DNS_KEY_PREFIX: &str = "State:/Network/Service/warren-";

/// The app ships OpenVPN 2.7, whose own DNS script must stay off: the helper owns DNS.
pub fn openvpn_system_args() -> Result<Vec<&'static str>, String> {
    Ok(vec!["--dns-updown", "disable"])
}

/// macOS uses the per-profile DNS rules with no setup.
pub fn check_dns_ready() -> Result<(), String> {
    Ok(())
}

/// Gives the socket that launchd made, or makes one.
pub fn listener() -> std::io::Result<UnixListener> {
    unsafe extern "C" {
        fn launch_activate_socket(name: *const c_char, fds: *mut *mut c_int, n: *mut usize) -> c_int;
    }
    let (mut fds, mut count) = (std::ptr::null_mut(), 0);
    if unsafe { launch_activate_socket(c"Listener".as_ptr(), &mut fds, &mut count) } != 0 || count == 0 {
        return bind_socket();
    }
    let listener = unsafe { UnixListener::from_raw_fd(*fds) };
    unsafe { libc::free(fds.cast()) };
    Ok(listener)
}

pub fn peer_user(stream: &UnixStream) -> Option<u32> {
    let (mut user, mut group) = (0, 0);
    (unsafe { libc::getpeereid(stream.as_raw_fd(), &mut user, &mut group) } == 0).then_some(user)
}

/// The person at the screen owns `/dev/console` on macOS.
pub fn console_user() -> Option<u32> {
    fs::metadata("/dev/console").map(|console| console.uid()).ok()
}

/// Only checked values go into `commands`: profile ids, parsed domains and typed addresses.
fn run_scutil(commands: &str) -> std::io::Result<String> {
    let mut scutil =
        Command::new("/usr/sbin/scutil").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
    if let Some(mut input) = scutil.stdin.take() {
        input.write_all(commands.as_bytes())?;
    }
    Ok(String::from_utf8_lossy(&scutil.wait_with_output()?.stdout).into_owned())
}

/// Safe to call when there is no rule.
pub fn remove_dns_rule(profile: &str, _device: &str) {
    let _ = run_scutil(&format!("remove {DNS_KEY_PREFIX}{profile}/DNS\n"));
}

/// Sends names in the domains to the DNS servers. A failure is only logged, so it always gives `Ok`.
pub fn set_dns_rule(state: &ProfileState, device: &str) -> Result<(), String> {
    let profile = &state.id;
    if state.dns_servers.is_empty() || state.domains.is_empty() {
        remove_dns_rule(profile, device);
        return Ok(());
    }
    let servers: Vec<String> = state.dns_servers.iter().map(Ipv4Addr::to_string).collect();
    let commands = format!(
        "d.init\nd.add ServerAddresses * {}\nd.add SupplementalMatchDomains * {}\n\
         set {DNS_KEY_PREFIX}{profile}/DNS\n",
        servers.join(" "),
        state.domains.join(" "),
    );
    if let Err(error) = run_scutil(&commands) {
        eprintln!("could not set the DNS rule of {profile}: {error}");
    }
    Ok(())
}

/// Also removes the rules that an earlier helper left, all in one `scutil` run.
pub fn remove_all_dns_rules() {
    let listing = run_scutil(&format!("list {DNS_KEY_PREFIX}.*/DNS\n")).unwrap_or_default();
    let keys = listing.split_whitespace().filter(|word| word.starts_with(DNS_KEY_PREFIX));
    let commands: String = keys.map(|key| format!("remove {key}\n")).collect();
    if !commands.is_empty() {
        let _ = run_scutil(&commands);
    }
}

/// A route that is already there gives "File exists".
pub fn add_route(route: Route, gateway: Ipv4Addr, _device: &str) -> Result<(), String> {
    let (network, netmask, gateway) = (route.network.to_string(), route.netmask.to_string(), gateway.to_string());
    let arguments = ["-n", "add", "-net", &network, "-netmask", &netmask, &gateway];
    run_cmd(Command::new("/sbin/route").args(arguments), "route add failed")
}
