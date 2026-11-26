//! Warren runs as two processes that come from this one program.
//!
//! - The tray process (`tray.rs`) lives for the whole life of the app. It never makes a web view.
//! - The window process (`window.rs`) lives only while the main window is open.
//!
//! They talk through a pipe with the messages in `protocol.rs`.
//!
//! The tray process also owns the VPN settings and talks to the root helper (`vpn.rs`).

mod protocol;
mod tray;
mod vpn;
mod window;

/// Starts the process in the mode that its arguments ask for.
///
/// - no argument: the tray process, and it opens the window at once.
/// - `--hidden`: the tray process only, as a launch at login does.
/// - `--window <light|dark|system>`: the window process. Only the tray process starts this mode.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [mode, theme] if mode == "--window" => window::run(
            context,
            protocol::ThemeMode::parse(theme).unwrap_or(protocol::ThemeMode::System),
        ),
        _ => tray::run(context, !arguments.iter().any(|arg| arg == "--hidden")),
    }
}
