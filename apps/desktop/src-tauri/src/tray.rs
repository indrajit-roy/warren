//! The tray process. It lives as long as the app, never makes a web view, and owns the tray icon, its
//! menu and the theme. It starts the window process, which ends when the window closes.

use std::io::{BufRead, BufReader, Write};
use std::{fs, path::Path, process::Child, process::Command, process::Stdio, sync::Mutex};

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Manager, RunEvent, Wry, tray::TrayIconBuilder};
use vpn_helper::protocol::Status;

use crate::{on_main_thread, protocol::Message, protocol::ThemeMode, vpn};

const TRAY_ID: &str = "main";
const VPN_TOGGLE_PREFIX: &str = "vpn-toggle:";
const THEME_PREFIX: &str = "theme:";
/// The folder of the app's files when the app had the name TinyTunl.
const OLD_CONFIG_DIR: &str = "dev.tinytunl.mvp";

#[derive(Default)]
struct TrayState {
    theme: Mutex<ThemeMode>,
    /// The running window process. Its standard input is the pipe that sends it messages.
    window: Mutex<Option<Child>>,
}

fn state(app: &AppHandle) -> &TrayState {
    app.state::<TrayState>().inner()
}

fn dispatch_action(app: &AppHandle, name: &str) {
    let name = name.trim();
    if let Some(theme) = name.strip_prefix(THEME_PREFIX).and_then(ThemeMode::parse) {
        set_theme(app, theme);
        tell_window(app, Message::Theme(theme));
    } else if let Some(profile) = name.strip_prefix(VPN_TOGGLE_PREFIX) {
        vpn::toggle(app, profile.to_owned());
    } else if name == "open-window" {
        open_window(app).unwrap_or_else(|error| eprintln!("could not open the window: {error}"));
    } else if name == "close-window" {
        tell_window(app, Message::Close);
    } else if name == "quit" {
        app.exit(0);
    }
}

/// Moves TinyTunl's files to `new_dir`, unless it exists, so a TinyTunl user keeps the theme and domain changes.
// shortcut: only for people who had TinyTunl, remove when no teammate has it installed.
fn move_old_config(new_dir: &Path) {
    let Some(old_dir) = new_dir.parent().map(|parent| parent.join(OLD_CONFIG_DIR)) else { return };
    if old_dir.is_dir()
        && !new_dir.exists()
        && let Err(error) = fs::rename(&old_dir, new_dir)
    {
        eprintln!("could not move the files of TinyTunl: {error}");
    }
}

/// Does not tell the window process.
fn set_theme(app: &AppHandle, theme: ThemeMode) {
    *state(app).theme.lock().unwrap() = theme;
    app.set_theme(theme.theme());
    refresh_menu(app);
    crate::write_config(app, "theme", &theme.to_string())
        .unwrap_or_else(|error| eprintln!("could not save the theme: {error}"));
}

/// Gives `false` when no window process took the message.
pub fn tell_window(app: &AppHandle, message: Message) -> bool {
    let mut window = state(app).window.lock().unwrap();
    let pipe = window.as_mut().and_then(|child| child.stdin.as_mut());
    pipe.is_some_and(|pipe| writeln!(pipe, "{message}").and_then(|()| pipe.flush()).is_ok())
}

pub fn window_is_open(app: &AppHandle) -> bool {
    state(app).window.lock().unwrap().is_some()
}

fn stop_window_process(app: &AppHandle) {
    let stopped = state(app).window.lock().unwrap().take();
    if let Some(mut child) = stopped {
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn open_window(app: &AppHandle) -> std::io::Result<()> {
    if tell_window(app, Message::Focus) {
        return Ok(());
    }
    stop_window_process(app);
    let theme = *state(app).theme.lock().unwrap();
    let mut child = Command::new(std::env::current_exe()?)
        .args(["--window", &theme.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let (child_id, replies) = (child.id(), child.stdout.take().expect("the pipe was requested above"));
    *state(app).window.lock().unwrap() = Some(child);
    // The window shows what is known now, and gets the fresh state when the helper answers.
    tell_window(app, Message::Vpn(vpn::view_json(app)));
    vpn::refresh(app);
    let app = app.clone();
    std::thread::spawn(move || {
        for line in BufReader::new(replies).lines().map_while(Result::ok) {
            match Message::parse(&line) {
                Some(Message::Theme(theme)) => on_main_thread(&app, move |app| set_theme(app, theme)),
                Some(Message::Vpn(command)) => vpn::handle_command(&app, &command),
                _ => {}
            }
        }
        // The pipe closed, so the window process ended. Forget it, unless a newer one took its place.
        let ended = state(&app).window.lock().unwrap().take_if(|child| child.id() == child_id);
        if let Some(mut ended) = ended {
            let _ = ended.wait();
        }
        vpn::close_link_if_idle(&app);
    });
    Ok(())
}

/// Reads commands from standard input, so tests and the memory benchmark need no clicks.
fn listen_for_automation(app: AppHandle) {
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            match Message::parse(&line) {
                Some(script @ Message::Eval(_)) => _ = tell_window(&app, script),
                Some(Message::Vpn(command)) => vpn::handle_command(&app, &command),
                _ => on_main_thread(&app, move |app| dispatch_action(app, &line)),
            }
        }
    });
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, label: &str, enabled| MenuItem::with_id(app, id, label, enabled, None::<&str>);
    let check = |id: &str, label: &str, on| CheckMenuItem::with_id(app, id, label, true, on, None::<&str>);
    let current_theme = *state(app).theme.lock().unwrap();
    let menu = Menu::new(app)?;
    menu.append(&item("open-window", "Open Warren", true)?)?;
    let theme_menu = Submenu::new(app, "Theme", true)?;
    for (theme, label) in [(ThemeMode::System, "System"), (ThemeMode::Light, "Light"), (ThemeMode::Dark, "Dark")] {
        theme_menu.append(&check(&format!("{THEME_PREFIX}{theme}"), label, theme == current_theme)?)?;
    }
    menu.append(&theme_menu)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    let (problem, profiles) = vpn::menu_entries(app);
    for (id, status) in &profiles {
        let note = match status {
            Status::Off => "",
            Status::Connecting => " (connecting…)",
            Status::Connected => " (connected)",
            Status::Failed { .. } => " (failed)",
        };
        menu.append(&check(&format!("{VPN_TOGGLE_PREFIX}{id}"), &format!("VPN: {id}{note}"), status.is_active())?)?;
    }
    if profiles.is_empty() {
        let note = problem.as_deref().unwrap_or("VPN: no profiles. Import one in the window.");
        menu.append(&item("vpn-note", note, false)?)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&item("quit", "Quit Warren", true)?)?;
    Ok(menu)
}

pub fn refresh_menu(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    if let Err(error) = build_menu(app).and_then(|menu| tray.set_menu(Some(menu))) {
        eprintln!("could not make the tray menu: {error}");
    }
}

pub fn run(context: tauri::Context, open_at_start: bool) {
    let app = tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle();
            #[cfg(target_os = "macos")]
            handle.set_activation_policy(tauri::ActivationPolicy::Accessory)?;
            app.manage(TrayState::default());
            // Before anything reads the saved files.
            if let Ok(config_dir) = handle.path().app_config_dir() {
                move_old_config(&config_dir);
            }
            app.manage(vpn::load(handle));
            // macOS: a black template glyph that the system colours for the menu bar. Linux has no
            // template images and the GNOME top bar is dark in both modes, so it gets a white glyph.
            #[cfg(target_os = "macos")]
            let icon = tauri::include_image!("icons/tray.png");
            #[cfg(not(target_os = "macos"))]
            let icon = tauri::include_image!("icons/tray-linux.png");
            TrayIconBuilder::with_id(TRAY_ID)
                .icon(icon)
                .icon_as_template(true)
                .tooltip("Warren")
                .on_menu_event(|app, event| dispatch_action(app, event.id.as_ref()))
                .build(handle)?;
            let saved_theme = crate::read_config(handle, "theme");
            set_theme(handle, saved_theme.as_deref().and_then(ThemeMode::parse).unwrap_or_default());
            // One question at start, so the menu lists the profiles. The link closes when no tunnel runs.
            vpn::refresh(handle);
            if std::env::var_os("WARREN_AUTOMATION").is_some() {
                listen_for_automation(handle.clone());
            }
            if open_at_start {
                open_window(handle)?;
            }
            Ok(())
        })
        .build(context)
        .expect("failed to build the tray process");
    app.run(|app, event| match event {
        // This process has no windows, so "the last window closed" must never stop it. Only Quit,
        // which gives an exit code, stops the app.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => {
            vpn::disconnect_all(app);
            stop_window_process(app);
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_config_moves_once_and_never_over_new_files() {
        let parent = std::env::temp_dir().join(format!("warren-move-test-{}", std::process::id()));
        let (old_dir, new_dir) = (parent.join(OLD_CONFIG_DIR), parent.join("dev.warren.mvp"));
        fs::create_dir_all(&old_dir).unwrap();
        fs::write(old_dir.join("theme"), "dark").unwrap();
        move_old_config(&new_dir);
        assert_eq!(fs::read_to_string(new_dir.join("theme")).unwrap(), "dark");
        assert!(!old_dir.exists(), "the old folder is gone after the move");
        // A person starts the old app again, so both folders are there. The new files must stay.
        fs::create_dir_all(&old_dir).unwrap();
        fs::write(old_dir.join("theme"), "light").unwrap();
        move_old_config(&new_dir);
        assert_eq!(fs::read_to_string(new_dir.join("theme")).unwrap(), "dark");
        fs::remove_dir_all(&parent).unwrap();
    }
}
