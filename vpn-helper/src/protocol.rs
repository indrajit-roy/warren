//! The messages between the tray process and the root helper.
//! Each message is one line of JSON on a local socket.

use std::net::Ipv4Addr;

use serde::{Deserialize, Serialize};

/// The socket that launchd makes for the helper.
#[cfg(not(target_os = "linux"))]
pub const SOCKET_PATH: &str = "/var/run/tinytunl-vpn.sock";
/// The socket that systemd makes for the helper (`tinytunl-vpnd.socket`).
#[cfg(target_os = "linux")]
pub const SOCKET_PATH: &str = "/run/tinytunl-vpn.sock";

/// One network that the VPN server asks the client to send through the tunnel.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Route {
    pub network: Ipv4Addr,
    pub netmask: Ipv4Addr,
}

/// What a client can ask the helper to do. Example line: `{"cmd":"disconnect","profile":"Util-Server"}`
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    /// Gives the state of all profiles.
    Status,
    /// Checks an OpenVPN profile and saves it for root only. `config` is the text of the `.ovpn` file.
    Import {
        name: String,
        config: String,
    },
    /// Deletes a saved profile. The profile must be disconnected.
    Remove {
        profile: String,
    },
    /// Starts a tunnel. `domains` are the names that go to the DNS server of this tunnel.
    Connect {
        profile: String,
        domains: Vec<String>,
    },
    Disconnect {
        profile: String,
    },
    /// Changes the domain list of a profile. A connected tunnel gets the new list at once.
    SetDomains {
        profile: String,
        domains: Vec<String>,
    },
    /// From the helper's own hook only (root): the tunnel is up, and this is what the server sent.
    HookUp {
        profile: String,
        /// The tunnel interface, for example `tun0`. Linux keeps the DNS rule on it.
        #[serde(default)]
        device: String,
        gateway: Ipv4Addr,
        routes: Vec<Route>,
        dns: Vec<Ipv4Addr>,
    },
}

/// What the helper sends back.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// Sent to each client after each change, and as the answer to each request that worked.
    State { profiles: Vec<ProfileState> },
    /// The answer to a request that failed.
    Error { message: String },
    /// The answer to `HookUp`.
    Ok,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ProfileState {
    pub id: String,
    pub status: Status,
    /// The DNS servers of the tunnel that the DNS rule uses.
    pub dns_servers: Vec<Ipv4Addr>,
    pub domains: Vec<String>,
    /// Routes that the helper did not add, each with the reason.
    pub skipped_routes: Vec<String>,
}

// shortcut: no "reconnecting" state, a tunnel that OpenVPN restarts by itself shows as connected;
// add it from the OpenVPN management interface if the soak test shows that users need it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Status {
    Off,
    Connecting,
    Connected,
    Failed { reason: String },
}

impl Status {
    /// True while an OpenVPN process runs for the profile.
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Connecting | Self::Connected)
    }
}
