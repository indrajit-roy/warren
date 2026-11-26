//! Linux: systemd starts the helper, systemd-resolved holds the DNS rules and `ip` adds the routes.

use std::{
    ffi::c_void,
    fs,
    net::Ipv4Addr,
    os::{
        fd::{AsRawFd, FromRawFd, RawFd},
        unix::{
            fs::PermissionsExt,
            net::{UnixListener, UnixStream},
        },
    },
    process::Command,
};

use vpn_helper::{
    net::prefix_length,
    protocol::{Route, SOCKET_PATH},
};

use super::last_error_line;

/// OpenVPN from the system package. It must be version 2.7 or newer for `--dns-updown`.
pub const OPENVPN: &str = "/usr/sbin/openvpn";
pub const PROFILE_DIR: &str = "/var/lib/tinytunl/profiles";
pub const RUN_DIR: &str = "/run/tinytunl-vpn";
pub const LOG_DIR: &str = "/var/log/tinytunl-vpn";
/// Settings that OpenVPN gets on this system only.
/// OpenVPN 2.7 on Linux can use the kernel's OpenVPN driver (DCO). When such an OpenVPN process is
/// killed, its interface and routes stay behind. A plain `tun` interface goes away with the process,
/// as on macOS. DCO also needs AEAD ciphers, and company profiles use AES-128-CBC.
pub const OPENVPN_SYSTEM_ARGS: &[&str] = &["--disable-dco"];
const RESOLVECTL: &str = "/usr/bin/resolvectl";
const LOGINCTL: &str = "/usr/bin/loginctl";
const IP: &str = "/usr/sbin/ip";

/// The first socket that systemd gives to a service. See `sd_listen_fds(3)`.
const SYSTEMD_FIRST_SOCKET: RawFd = 3;

/// Gives the socket that systemd made for the helper (`tinytunl-vpnd.socket`).
/// When the helper was not started by systemd (a test run by hand), it makes the socket itself.
pub fn listener() -> std::io::Result<UnixListener> {
    let number = |name: &str| std::env::var(name).ok()?.parse::<u32>().ok();
    let from_systemd = number("LISTEN_PID") == Some(std::process::id())
        && number("LISTEN_FDS").is_some_and(|count| count >= 1);
    if from_systemd {
        // systemd gives the socket without close-on-exec. Without this flag, each OpenVPN
        // process would keep a copy of the socket.
        unsafe { libc::fcntl(SYSTEMD_FIRST_SOCKET, libc::F_SETFD, libc::FD_CLOEXEC) };
        return Ok(unsafe { UnixListener::from_raw_fd(SYSTEMD_FIRST_SOCKET) });
    }
    let _ = fs::remove_file(SOCKET_PATH);
    let listener = UnixListener::bind(SOCKET_PATH)?;
    fs::set_permissions(SOCKET_PATH, fs::Permissions::from_mode(0o666))?;
    Ok(listener)
}

/// Gives the user id of the process on the other end of a socket.
pub fn peer_user(stream: &UnixStream) -> Option<u32> {
    let mut credentials = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length = size_of::<libc::ucred>() as libc::socklen_t;
    let result = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut credentials).cast::<c_void>(),
            &mut length,
        )
    };
    (result == 0).then_some(credentials.uid)
}

/// Runs `loginctl` and gives its output with no space at the ends.
fn loginctl(arguments: &[&str]) -> Option<String> {
    let output = Command::new(LOGINCTL).args(arguments).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Gives the user id of the person at the screen: the user of the active session on `seat0`.
/// On Linux, root owns `/dev/console`, so the macOS check does not work here.
pub fn console_user() -> Option<u32> {
    let session = loginctl(&["show-seat", "seat0", "--property=ActiveSession", "--value"])?;
    if session.is_empty() {
        return None;
    }
    loginctl(&["show-session", &session, "--property=User", "--value"])?
        .parse()
        .ok()
}

/// Runs `resolvectl` with arguments. Only checked values go in: interface names, parsed domains
/// and typed addresses. No shell reads them.
fn resolvectl(arguments: &[String]) -> Result<(), String> {
    let output = Command::new(RESOLVECTL)
        .args(arguments)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(last_error_line(&output.stderr, "resolvectl failed"))
    }
}

/// Removes the DNS settings of a tunnel interface. It is safe to call when there are none, or
/// when the interface is already gone.
pub fn remove_dns_rule(_profile: &str, device: &str) {
    if !device.is_empty() {
        let _ = resolvectl(&["revert".to_owned(), device.to_owned()]);
    }
}

/// Makes the rule "names that end in one of `domains` go to `servers`" on the tunnel interface.
/// The `~` makes each domain a routing-only domain: it picks the server, and it is not added to
/// short names. `default-route false` keeps all other names away from this server.
/// With no server or no domain there is nothing to rule, so it removes the rule.
pub fn set_dns_rule(profile: &str, device: &str, servers: &[Ipv4Addr], domains: &[String]) {
    if device.is_empty() || servers.is_empty() || domains.is_empty() {
        return remove_dns_rule(profile, device);
    }
    let with_device = |command: &str, values: Vec<String>| {
        let mut arguments = vec![command.to_owned(), device.to_owned()];
        arguments.extend(values);
        arguments
    };
    let steps = [
        with_device("dns", servers.iter().map(Ipv4Addr::to_string).collect()),
        with_device(
            "domain",
            domains.iter().map(|domain| format!("~{domain}")).collect(),
        ),
        with_device("default-route", vec!["false".to_owned()]),
    ];
    for step in steps {
        if let Err(error) = resolvectl(&step) {
            eprintln!("could not set the DNS rule of {profile} on {device}: {error}");
            return;
        }
    }
}

/// systemd-resolved keeps DNS settings on the interface, and the interface goes away with its
/// OpenVPN process. The cleanup stops each OpenVPN process that an earlier helper left, so no
/// rule stays behind and there is nothing more to remove.
pub fn remove_all_dns_rules() {}

/// Sends the traffic for one network through the tunnel.
/// When the route is already there, the error has the words "File exists".
pub fn add_route(route: Route, gateway: Ipv4Addr, device: &str) -> Result<(), String> {
    let prefix = prefix_length(route.netmask)
        .ok_or_else(|| format!("the netmask {} is not a prefix", route.netmask))?;
    let mut command = Command::new(IP);
    command
        .args(["route", "add"])
        .arg(format!("{}/{prefix}", route.network))
        .arg("via")
        .arg(gateway.to_string());
    if !device.is_empty() {
        command.arg("dev").arg(device);
    }
    let output = command.output().map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(last_error_line(&output.stderr, "ip route add failed"))
    }
}
