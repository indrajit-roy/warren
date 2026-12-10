//! The messages between the tray process and the root helper: one line of JSON each.

use std::net::Ipv4Addr;

use serde::{Deserialize, Serialize};

/// systemd (`warren-vpnd.socket`) or launchd makes this socket for the helper.
#[cfg(target_os = "linux")]
pub const SOCKET_PATH: &str = "/run/warren-vpn.sock";
#[cfg(not(target_os = "linux"))]
pub const SOCKET_PATH: &str = "/var/run/warren-vpn.sock";

#[rustfmt::skip]
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Route { pub network: Ipv4Addr, pub netmask: Ipv4Addr }

/// Example: `{"cmd":"disconnect","profile":"Util-Server"}`. `config` is the `.ovpn` text.
#[rustfmt::skip]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Status,
    Import { name: String, config: String },
    Remove { profile: String },
    Connect { profile: String, domains: Vec<String> },
    Disconnect { profile: String },
    SetDomains { profile: String, domains: Vec<String> },
    /// Only the helper's own hook (root) sends this when a tunnel is up.
    HookUp(TunnelUp),
}

/// What OpenVPN tells the hook about a tunnel that came up. `device` is e.g. `tun0`.
#[rustfmt::skip]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TunnelUp {
    pub profile: String, #[serde(default)] pub device: String, pub gateway: Ipv4Addr, pub routes: Vec<Route>,
    pub dns: Vec<Ipv4Addr>,
}

#[rustfmt::skip]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// Sent to each client after each change, and as the answer to each request that worked.
    State { profiles: Vec<ProfileState> },
    Error { message: String },
    /// The answer to `HookUp`.
    Ok,
}

#[rustfmt::skip]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub struct ProfileState {
    pub id: String, pub status: Status, pub dns_servers: Vec<Ipv4Addr>, pub domains: Vec<String>,
    /// Routes that the helper did not add, each with the reason.
    pub skipped_routes: Vec<String>,
}

#[rustfmt::skip]
impl ProfileState {
    pub fn off(id: String) -> Self { Self { id, ..Self::default() } }
}

// shortcut: no "reconnecting" state, a tunnel that OpenVPN restarts by itself shows as connected;
// add it from the OpenVPN management interface if the soak test shows that users need it.
#[rustfmt::skip]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Status {
    #[default] Off,
    Connecting,
    Connected,
    Failed { reason: String },
}

#[rustfmt::skip]
impl Status {
    /// True while an OpenVPN process runs for the profile.
    pub fn is_active(&self) -> bool { matches!(self, Self::Connecting | Self::Connected) }
}

/// Example: `json_line(&Request::Status)` is `{"cmd":"status"}\n`.
pub fn json_line(message: &impl Serialize) -> String {
    serde_json::to_string(message).expect("messages have only strings and lists") + "\n"
}
