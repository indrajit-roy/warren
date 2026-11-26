//! The window process. It holds the main window and its web view, and nothing else.
//!
//! The tray process starts it when the user opens the window. When the window closes, this
//! process ends, so the system takes back all the memory of the web view.

use std::{
    io::{BufRead, Write},
    sync::Mutex,
};

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::protocol::{Message, ThemeMode};

const MAIN_WINDOW: &str = "main";
const THEME_CHANGED_EVENT: &str = "theme-changed";
const VPN_CHANGED_EVENT: &str = "vpn-changed";

/// The theme setting that the window has now.
struct WindowState {
    theme: Mutex<ThemeMode>,
    /// The last VPN view from the tray process, or null before the first one.
    vpn: Mutex<serde_json::Value>,
}

/// Makes `theme` the theme setting of the window and tells the web page about it. With
/// `ThemeMode::System`, the window and the page follow the system from then on.
fn apply_theme(app: &AppHandle, theme: ThemeMode) {
    *app.state::<WindowState>().theme.lock().unwrap() = theme;
    app.set_theme(theme.theme());
    #[cfg(target_os = "linux")]
    let _ = app.run_on_main_thread(move || apply_gtk_theme(theme));
    let _ = app.emit(THEME_CHANGED_EVENT, theme);
}

/// Linux only: makes the GTK theme of this process match `theme`. It must run on the main thread.
/// For dark and for system, it gives back the GTK theme that the system had at start.
///
/// Tauri only sets the GTK "prefer dark" flag. WebKitGTK also takes a GTK theme whose name ends in
/// "-dark" as dark. So with a dark system theme such as "Yaru-dark", the page and the title bar
/// stay dark. For light, this process uses the light variant ("Yaru"). The system setting does
/// not change.
#[cfg(target_os = "linux")]
// shortcut: "system" keeps the GTK theme name read at start, so a change of that name while the
// window is open shows only in the next window. Upgrade if people on Linux report it.
fn apply_gtk_theme(theme: ThemeMode) {
    use gtk::prelude::GtkSettingsExt;
    use std::sync::OnceLock;

    /// The GTK theme of the system, read before this process changes it.
    static SYSTEM_THEME: OnceLock<Option<String>> = OnceLock::new();
    let Some(settings) = gtk::Settings::default() else {
        return;
    };
    let Some(system_theme) = SYSTEM_THEME
        .get_or_init(|| settings.gtk_theme_name().map(String::from))
        .as_deref()
    else {
        return;
    };
    let name = match theme {
        ThemeMode::Light => system_theme.strip_suffix("-dark").unwrap_or(system_theme),
        _ => system_theme,
    };
    if settings.gtk_theme_name().as_deref() != Some(name) {
        settings.set_gtk_theme_name(Some(name));
    }
}

/// Gives the theme setting to the web page. The result is "light", "dark" or "system".
#[tauri::command]
fn get_theme(state: tauri::State<WindowState>) -> ThemeMode {
    *state.theme.lock().unwrap()
}

/// Makes `theme` the theme setting, tells the tray process, and gives the setting back.
#[tauri::command]
fn set_theme(app: AppHandle, theme: ThemeMode) -> ThemeMode {
    apply_theme(&app, theme);
    let mut tray = std::io::stdout().lock();
    let _ = writeln!(tray, "{}", Message::Theme(theme)).and_then(|()| tray.flush());
    theme
}

/// Gives the last VPN view to the web page. It is null until the tray process sends the first one.
#[tauri::command]
fn get_vpn(state: tauri::State<WindowState>) -> serde_json::Value {
    state.vpn.lock().unwrap().clone()
}

/// Sends one VPN command from the web page to the tray process, which owns the VPN.
/// Example command: `{"cmd":"connect","profile":"Util-Server"}`
#[tauri::command]
fn send_vpn_command(command: serde_json::Value) {
    let mut tray = std::io::stdout().lock();
    let _ = writeln!(tray, "{}", Message::Vpn(command.to_string())).and_then(|()| tray.flush());
}

/// Prints text from the web page to standard error.
/// Automation uses it to read the page when there is no screen to look at.
#[tauri::command]
fn report(text: String) {
    eprintln!("{text}");
}

/// Does what one message from the tray process asks.
fn handle_message(app: &AppHandle, message: Message) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    match message {
        Message::Theme(theme) => apply_theme(app, theme),
        Message::Focus => {
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
        Message::Close => {
            let _ = window.close();
        }
        Message::Vpn(json) => {
            if let Ok(view) = serde_json::from_str::<serde_json::Value>(&json) {
                *app.state::<WindowState>().vpn.lock().unwrap() = view.clone();
                let _ = app.emit(VPN_CHANGED_EVENT, view);
            }
        }
        Message::Eval(script) => {
            if std::env::var_os("WARREN_AUTOMATION").is_some() {
                let _ = window.eval(script);
            }
        }
    }
}

/// Reads messages from the tray process until the pipe closes.
/// A closed pipe means the tray process is gone, so this process stops too.
fn listen_to_tray(app: AppHandle) {
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Some(message) = Message::parse(&line) {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || handle_message(&handle, message));
            }
        }
        app.exit(0);
    });
}

/// Runs the window process until the user closes the window.
pub fn run(context: tauri::Context, theme: ThemeMode) {
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut app = tauri::Builder::default()
        .manage(WindowState {
            theme: Mutex::new(theme),
            vpn: Mutex::new(serde_json::Value::Null),
        })
        .invoke_handler(tauri::generate_handler![
            get_theme,
            set_theme,
            get_vpn,
            send_vpn_command,
            report
        ])
        .setup(move |app| {
            let handle = app.handle();
            handle.set_theme(theme.theme());
            #[cfg(target_os = "linux")]
            apply_gtk_theme(theme);
            let window = WebviewWindowBuilder::new(handle, MAIN_WINDOW, WebviewUrl::default())
                .title("Warren")
                .inner_size(900.0, 640.0);
            // macOS: the page fills the window up to its top edge, and the three window buttons
            // lie over it. So the top of the window has the colour of the page in each theme. The
            // title bar of the system kept its old colour after a theme change. The page keeps a
            // strip of 28 free for the buttons (`TitleStrip.tsx`), so the window is 28 higher.
            #[cfg(target_os = "macos")]
            let window = window
                .title_bar_style(tauri::TitleBarStyle::Overlay)
                .hidden_title(true)
                .inner_size(900.0, 668.0);
            window.build()?.set_focus()?;
            listen_to_tray(handle.clone());
            Ok(())
        })
        .build(context)
        .expect("failed to build the window process");
    // The app bundle is marked as an agent (no Dock icon). Only this process is in the Dock.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Regular);
    app.run(|_app, _event| {});
}
