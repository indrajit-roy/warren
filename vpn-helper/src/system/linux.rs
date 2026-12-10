//! Linux: systemd starts the helper, systemd-resolved holds the DNS rules and `ip` adds the routes.

use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::net::{UnixListener, UnixStream};
use std::{fs, net::Ipv4Addr, process::Command};

use super::{bind_socket, run_cmd};
use vpn_helper::{net::prefix_length, protocol::ProfileState, protocol::Route};

/// OpenVPN 2.6 or newer from the system package.
pub const OPENVPN: &str = "/usr/sbin/openvpn";
pub const PROFILE_DIR: &str = "/var/lib/warren/profiles";
pub const RUN_DIR: &str = "/run/warren-vpn";
pub const LOG_DIR: &str = "/var/log/warren-vpn";
/// The `/etc/resolv.conf` name servers of systemd-resolved: its stub and its proxy.
const RESOLVED_STUBS: [&str; 2] = ["127.0.0.53", "127.0.0.54"];

/// Gives the socket that systemd made (`warren-vpnd.socket`), or makes one.
pub fn listener() -> std::io::Result<UnixListener> {
    let number = |name: &str| std::env::var(name).ok()?.parse::<u32>().ok();
    if number("LISTEN_PID") != Some(std::process::id()) || number("LISTEN_FDS").is_none_or(|count| count < 1) {
        return bind_socket();
    }
    // The first socket is fd 3 (`sd_listen_fds(3)`). It has no close-on-exec, so each OpenVPN would keep a copy.
    unsafe { libc::fcntl(3, libc::F_SETFD, libc::FD_CLOEXEC) };
    Ok(unsafe { UnixListener::from_raw_fd(3) })
}

pub fn peer_user(stream: &UnixStream) -> Option<u32> {
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut length = size_of::<libc::ucred>() as libc::socklen_t;
    let (fd, cred_ptr) = (stream.as_raw_fd(), (&raw mut cred).cast());
    let result = unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_PEERCRED, cred_ptr, &mut length) };
    (result == 0).then_some(cred.uid)
}

/// Gives (major, minor) from `openvpn --version`: "OpenVPN 2.6.19 x86_64-pc-linux-gnu ..." gives (2, 6).
fn openvpn_version() -> Option<(u32, u32)> {
    let output = Command::new(OPENVPN).arg("--version").output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut parts = text.split_whitespace().nth(1)?.split(|letter: char| !letter.is_ascii_digit());
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// - `--disable-dco`: a killed DCO OpenVPN leaves its interface and routes, and DCO needs AEAD ciphers.
/// - `--dns-updown disable`: the 2.7 DNS script changes system DNS. 2.6 stops at it, so 2.6 does not get
///   it; an unknown version does, as a clear failure is better than DNS rules that break with no sign.
pub fn openvpn_system_args() -> Result<Vec<&'static str>, String> {
    let version = openvpn_version();
    if let Some((major, minor)) = version.filter(|version| *version < (2, 6)) {
        return Err(format!("OpenVPN {major}.{minor} is too old. Warren needs OpenVPN 2.6 or newer"));
    }
    let mut arguments = vec!["--disable-dco"];
    if version.is_none_or(|version| version >= (2, 7)) {
        arguments.extend(["--dns-updown", "disable"]);
    }
    Ok(arguments)
}

/// The DNS rules work only when programs ask systemd-resolved. Debian, Arch and openSUSE can run it
/// while `/etc/resolv.conf` uses another server.
pub fn check_dns_ready() -> Result<(), String> {
    let resolv_conf = fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
    let uses_resolved = resolv_conf.lines().any(|line| {
        let mut words = line.split_whitespace();
        words.next() == Some("nameserver") && words.next().is_some_and(|stub| RESOLVED_STUBS.contains(&stub))
    });
    let help = "company names need systemd-resolved, but /etc/resolv.conf does not use it. Run: \
                sudo systemctl enable --now systemd-resolved && \
                sudo ln -sf ../run/systemd/resolve/stub-resolv.conf /etc/resolv.conf";
    if uses_resolved { Ok(()) } else { Err(help.to_owned()) }
}

fn loginctl(arguments: &[&str]) -> Option<String> {
    let output = Command::new("/usr/bin/loginctl").args(arguments).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The user of the active session on `seat0` (root owns `/dev/console` on Linux).
pub fn console_user() -> Option<u32> {
    let session = loginctl(&["show-seat", "seat0", "--property=ActiveSession", "--value"])
        .filter(|session| !session.is_empty())?;
    loginctl(&["show-session", &session, "--property=User", "--value"])?.parse().ok()
}

/// Only checked values go in, and no shell.
fn resolvectl(command: &str, device: &str, values: &[String]) -> Result<(), String> {
    run_cmd(Command::new("/usr/bin/resolvectl").args([command, device]).args(values), "resolvectl failed")
}

/// Safe when there are no settings or the interface is gone.
pub fn remove_dns_rule(_profile: &str, device: &str) {
    if !device.is_empty() {
        let _ = resolvectl("revert", device, &[]);
    }
}

/// `~` makes a routing-only domain (not added to short names); `default-route false` keeps other names away.
pub fn set_dns_rule(state: &ProfileState, device: &str) -> Result<(), String> {
    if device.is_empty() || state.dns_servers.is_empty() || state.domains.is_empty() {
        remove_dns_rule(&state.id, device);
        return Ok(());
    }
    let steps: [(&str, Vec<String>); 3] = [
        ("dns", state.dns_servers.iter().map(Ipv4Addr::to_string).collect()),
        ("domain", state.domains.iter().map(|domain| format!("~{domain}")).collect()),
        ("default-route", vec!["false".to_owned()]),
    ];
    for (command, values) in steps {
        resolvectl(command, device, &values).map_err(|error| {
            format!("systemd-resolved did not take the DNS rule of {} on {device}: {error}", state.id)
        })?;
    }
    Ok(())
}

/// The DNS settings go away with the interface, so with the OpenVPN processes that the cleanup stops.
pub fn remove_all_dns_rules() {}

/// A route that is already there gives "File exists".
pub fn add_route(route: Route, gateway: Ipv4Addr, device: &str) -> Result<(), String> {
    let prefix =
        prefix_length(route.netmask).ok_or_else(|| format!("the netmask {} is not a prefix", route.netmask))?;
    let network = format!("{}/{prefix}", route.network);
    let device_args = if device.is_empty() { vec![] } else { vec!["dev", device] };
    let arguments = ["route", "add", &network, "via", &gateway.to_string()];
    run_cmd(Command::new("/usr/sbin/ip").args(arguments).args(device_args), "ip route add failed")
}
