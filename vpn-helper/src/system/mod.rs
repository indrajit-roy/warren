//! The parts of the helper that are different on each operating system.
//!
//! Each system module gives the same items:
//!
//! - `OPENVPN`, `PROFILE_DIR`, `RUN_DIR`, `LOG_DIR`: where the files are.
//! - `openvpn_system_args()`: settings that OpenVPN gets on this system only.
//! - `check_dns_ready()`: checks that the system can take per-tunnel DNS rules.
//! - `listener()`: the socket that the service manager (launchd or systemd) made for the helper.
//! - `peer_user(stream)`: the user id of the process on the other end of the socket.
//! - `console_user()`: the user id of the person at the screen.
//! - `set_dns_rule`, `remove_dns_rule`, `remove_all_dns_rules`: split DNS for one tunnel.
//!   `set_dns_rule` gives an error when company names will not reach the company server.
//! - `add_route(route, gateway, device)`: sends one network through a tunnel.
//!
//! `device` is the tunnel interface that OpenVPN made, for example `utun5` or `tun0`. macOS keys
//! its DNS rule by profile and does not use it. Linux keys DNS settings by interface.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
compile_error!("the VPN helper supports macOS and Linux only");

/// Gives the text after the last line break of a command's error output, as a short reason.
fn last_error_line(stderr: &[u8], fallback: &str) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .last()
        .unwrap_or(fallback)
        .trim()
        .to_owned()
}
