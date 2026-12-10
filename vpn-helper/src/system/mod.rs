//! The parts that differ per system. `device` is the tunnel interface (`utun5`, `tun0`): Linux keys DNS
//! settings by it, macOS by profile. A `set_dns_rule` error means company names miss the company server.

use std::os::unix::{fs::PermissionsExt, net::UnixListener};
use std::{fs, process::Command};

use vpn_helper::protocol::SOCKET_PATH;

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

/// For a test run by hand. All users may open the socket; `peer_user` decides who may use it.
fn bind_socket() -> std::io::Result<UnixListener> {
    let _ = fs::remove_file(SOCKET_PATH);
    let listener = UnixListener::bind(SOCKET_PATH)?;
    fs::set_permissions(SOCKET_PATH, fs::Permissions::from_mode(0o666))?;
    Ok(listener)
}

/// Runs a command. On failure the error is the last line of its error output, or `fallback`.
fn run_cmd(command: &mut Command, fallback: &str) -> Result<(), String> {
    let output = command.output().map_err(|error| error.to_string())?;
    if output.status.success() {
        return Ok(());
    }
    Err(String::from_utf8_lossy(&output.stderr).lines().last().unwrap_or(fallback).trim().to_owned())
}
