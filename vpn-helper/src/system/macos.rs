//! macOS: launchd starts the helper, `scutil` holds the DNS rules and `route` adds the routes.

use std::{
    ffi::{c_char, c_int},
    fs,
    io::Write,
    net::Ipv4Addr,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{
            fs::{MetadataExt, PermissionsExt},
            net::{UnixListener, UnixStream},
        },
    },
    process::{Command, Stdio},
};

use vpn_helper::protocol::{Route, SOCKET_PATH};

use super::last_error_line;

pub const OPENVPN: &str = "/Library/Application Support/Warren/bin/openvpn";
pub const PROFILE_DIR: &str = "/Library/Application Support/Warren/profiles";
pub const RUN_DIR: &str = "/var/run/warren-vpn";
pub const LOG_DIR: &str = "/var/log/warren-vpn";
/// Gives the settings that OpenVPN gets on this system only. The app ships OpenVPN 2.7, which has
/// its own DNS script. The helper owns DNS, so the script is off.
pub fn openvpn_system_args() -> Result<Vec<&'static str>, String> {
    Ok(vec!["--dns-updown", "disable"])
}

/// macOS sends names to the per-profile DNS rules with no setup, so there is nothing to check.
pub fn check_dns_ready() -> Result<(), String> {
    Ok(())
}
const DNS_KEY_PREFIX: &str = "State:/Network/Service/warren-";

/// Gives the socket that launchd made for the helper.
/// When the helper was not started by launchd (a test run by hand), it makes the socket itself.
pub fn listener() -> std::io::Result<UnixListener> {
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

/// Gives the user id of the process on the other end of a socket.
pub fn peer_user(stream: &UnixStream) -> Option<u32> {
    let (mut user, mut group) = (0, 0);
    let result = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut user, &mut group) };
    (result == 0).then_some(user)
}

/// Gives the user id of the person at the screen. macOS gives them `/dev/console`.
pub fn console_user() -> Option<u32> {
    fs::metadata("/dev/console")
        .map(|console| console.uid())
        .ok()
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
pub fn remove_dns_rule(profile: &str, _device: &str) {
    let _ = run_scutil(&format!("remove {DNS_KEY_PREFIX}{profile}/DNS\n"));
}

/// Makes the rule "names that end in one of `domains` go to `servers`" for a profile.
/// With no server or no domain there is nothing to rule, so it removes the rule.
/// A failure is only logged, so it always gives `Ok`.
pub fn set_dns_rule(
    profile: &str,
    device: &str,
    servers: &[Ipv4Addr],
    domains: &[String],
) -> Result<(), String> {
    if servers.is_empty() || domains.is_empty() {
        remove_dns_rule(profile, device);
        return Ok(());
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
    Ok(())
}

/// Removes each DNS rule that a helper made, also one that an earlier helper left.
pub fn remove_all_dns_rules() {
    let listing = run_scutil(&format!("list {DNS_KEY_PREFIX}.*/DNS\n")).unwrap_or_default();
    for key in listing
        .split_whitespace()
        .filter(|word| word.starts_with(DNS_KEY_PREFIX))
    {
        let _ = run_scutil(&format!("remove {key}\n"));
    }
}

/// Sends the traffic for one network through the tunnel.
/// When the route is already there, the error has the words "File exists".
pub fn add_route(route: Route, gateway: Ipv4Addr, _device: &str) -> Result<(), String> {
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
        Err(last_error_line(&output.stderr, "route add failed"))
    }
}
