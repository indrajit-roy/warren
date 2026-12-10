//! The window process. It holds only the main window and its web view. It ends when the window closes,
//! so the system takes back all the memory of the web view.

use std::{io::BufRead, io::Write, sync::Mutex};

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::protocol::{Message, ThemeMode};

const MAIN_WINDOW: &str = "main";

struct WindowState {
    theme: Mutex<ThemeMode>,
    /// The last VPN view from the tray process, or null before the first one.
    vpn: Mutex<Value>,
}

fn apply_theme(app: &AppHandle, theme: ThemeMode) {
    *app.state::<WindowState>().theme.lock().unwrap() = theme;
    app.set_theme(theme.theme());
    #[cfg(target_os = "linux")]
    let _ = app.run_on_main_thread(move || apply_gtk_theme(theme));
    let _ = app.emit("theme-changed", theme);
}

/// Linux, main thread only. Tauri sets only the GTK "prefer dark" flag, but WebKitGTK also takes a
/// theme whose name ends in "-dark" (such as "Yaru-dark") as dark. So light uses the light variant
/// ("Yaru"), and dark and system give back the GTK theme the system had at start.
// shortcut: "system" keeps the GTK theme name read at start, so a change of that name while the
// window is open shows only in the next window. Upgrade if people on Linux report it.
#[cfg(target_os = "linux")]
fn apply_gtk_theme(theme: ThemeMode) {
    use gtk::prelude::GtkSettingsExt;
    static SYSTEM_THEME: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    let Some(settings) = gtk::Settings::default() else { return };
    let system_theme = SYSTEM_THEME.get_or_init(|| settings.gtk_theme_name().map(String::from));
    let Some(system_theme) = system_theme.as_deref() else { return };
    let light_variant = system_theme.strip_suffix("-dark").filter(|_| theme == ThemeMode::Light);
    let name = light_variant.unwrap_or(system_theme);
    if settings.gtk_theme_name().as_deref() != Some(name) {
        settings.set_gtk_theme_name(Some(name));
    }
}

/// The tray process reads the standard output of this process.
fn reply(message: Message) {
    let mut tray = std::io::stdout().lock();
    let _ = writeln!(tray, "{message}").and_then(|()| tray.flush());
}

#[rustfmt::skip]
#[tauri::command]
fn get_theme(state: State<WindowState>) -> ThemeMode { *state.theme.lock().unwrap() }

#[tauri::command]
fn set_theme(app: AppHandle, theme: ThemeMode) -> ThemeMode {
    apply_theme(&app, theme);
    reply(Message::Theme(theme));
    theme
}

#[rustfmt::skip]
#[tauri::command]
fn get_vpn(state: State<WindowState>) -> Value { state.vpn.lock().unwrap().clone() }

/// Example: `{"cmd":"connect","profile":"Util-Server"}`.
#[rustfmt::skip]
#[tauri::command]
fn send_vpn_command(command: Value) { reply(Message::Vpn(command.to_string())) }

/// Prints text from the page to standard error, so automation can read the page with no screen.
#[rustfmt::skip]
#[tauri::command]
fn report(text: String) { eprintln!("{text}") }

fn handle_message(app: &AppHandle, message: Message) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else { return };
    match message {
        Message::Theme(theme) => apply_theme(app, theme),
        Message::Focus => _ = (window.unminimize(), window.set_focus()),
        Message::Close => _ = window.close(),
        Message::Vpn(json) => {
            if let Ok(view) = serde_json::from_str::<Value>(&json) {
                *app.state::<WindowState>().vpn.lock().unwrap() = view.clone();
                let _ = app.emit("vpn-changed", view);
            }
        }
        Message::Eval(script) if std::env::var_os("WARREN_AUTOMATION").is_some() => _ = window.eval(script),
        Message::Eval(_) => {}
    }
}

pub fn run(context: tauri::Context, theme: ThemeMode) {
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut app = tauri::Builder::default()
        .manage(WindowState { theme: Mutex::new(theme), vpn: Mutex::new(Value::Null) })
        .invoke_handler(tauri::generate_handler![get_theme, set_theme, get_vpn, send_vpn_command, report])
        .setup(move |app| {
            let handle = app.handle().clone();
            handle.set_theme(theme.theme());
            #[cfg(target_os = "linux")]
            apply_gtk_theme(theme);
            let window = WebviewWindowBuilder::new(&handle, MAIN_WINDOW, WebviewUrl::default())
                .title("Warren")
                .inner_size(900.0, 640.0);
            // macOS: the page fills the window up to its top edge, under the window buttons, so the top
            // has the page colour in each theme. The page keeps a 28 high strip for the buttons.
            #[cfg(target_os = "macos")]
            let window =
                window.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true).inner_size(900.0, 668.0);
            window.build()?.set_focus()?;
            // A closed pipe means the tray process is gone, so this process stops too.
            std::thread::spawn(move || {
                for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                    if let Some(message) = Message::parse(&line) {
                        crate::on_main_thread(&handle, move |app| handle_message(app, message));
                    }
                }
                handle.exit(0);
            });
            Ok(())
        })
        .build(context)
        .expect("failed to build the window process");
    // The app bundle is marked as an agent (no Dock icon). Only this process is in the Dock.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Regular);
    app.run(|_app, _event| {});
}
