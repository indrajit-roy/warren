//! Warren runs as two processes of this one program. The tray process (`tray.rs`) lives as long as the
//! app, owns the VPN (`vpn.rs`) and never makes a web view. The window process (`window.rs`) lives only
//! while the main window is open. They talk with the lines in `protocol.rs`.

use std::{fs, io};

use protocol::ThemeMode;
use tauri::{AppHandle, Manager};

mod protocol;
mod tray;
mod vpn;
mod window;

/// No arguments: the tray process, which opens the window at once. `--hidden`: the tray process only
/// (launch at login). `--window <light|dark|system>`: the window process, which the tray starts.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [mode, theme] if mode == "--window" => window::run(context, ThemeMode::parse(theme).unwrap_or_default()),
        _ => tray::run(context, !arguments.iter().any(|arg| arg == "--hidden")),
    }
}

/// Runs `action` on the main thread, where Tauri wants menu, theme and window changes.
fn on_main_thread(app: &AppHandle, action: impl FnOnce(&AppHandle) + Send + 'static) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || action(&handle));
}

fn read_config(app: &AppHandle, name: &str) -> Option<String> {
    fs::read_to_string(app.path().app_config_dir().ok()?.join(name)).ok()
}

/// Does nothing when the system gives no config folder.
fn write_config(app: &AppHandle, name: &str, text: &str) -> io::Result<()> {
    let Ok(dir) = app.path().app_config_dir() else { return Ok(()) };
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(name), text)
}
