//! The parts of the VPN helper that have no side effects.
//!
//! The tray process uses `protocol` to talk to the helper. The helper uses all three modules.

pub mod net;
pub mod profile;
pub mod protocol;
