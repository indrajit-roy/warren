//! The tray process. It lives for the whole life of the app and never makes a web view.
//!
//! It owns the tray icon, its native menu, and the theme. It starts the window process when the
//! user opens the window, and that process ends when the window closes.

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::Mutex,
};

use tauri::{
    AppHandle, Manager, RunEvent, Wry,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
};
use vpn_helper::protocol::Status;

use crate::{
    protocol::{Message, ThemeMode},
    vpn,
};

const TRAY_ID: &str = "main";
const VPN_TOGGLE_PREFIX: &str = "vpn-toggle:";
const THEME_PREFIX: &str = "theme:";
const NO_PROFILES: &str = "VPN: no profiles. Import one in the window.";

/// The running window process and the pipe to send it messages.
struct WindowProcess {
    child: Child,
    messages: ChildStdin,
}

/// State that lives as long as the tray does.
struct TrayState {
    theme: Mutex<ThemeMode>,
    window_process: Mutex<Option<WindowProcess>>,
}

/// One thing the user can ask the tray process to do.
/// The tray menu and the automation channel both send these, so they run the same code.
enum Action {
    OpenWindow,
    CloseWindow,
    SetTheme(ThemeMode),
    /// Turns the VPN profile with this id on or off.
    ToggleVpn(String),
    Quit,
}

impl Action {
    /// Reads an action from its text name. Examples: `Action::parse("vpn-toggle:Util-Server")`,
    /// `Action::parse("theme:system")`.
    fn parse(name: &str) -> Option<Self> {
        match name.trim() {
            "open-window" => Some(Self::OpenWindow),
            "close-window" => Some(Self::CloseWindow),
            "quit" => Some(Self::Quit),
            other => match other.strip_prefix(THEME_PREFIX) {
                Some(theme) => ThemeMode::parse(theme).map(Self::SetTheme),
                None => other
                    .strip_prefix(VPN_TOGGLE_PREFIX)
                    .map(|profile| Self::ToggleVpn(profile.to_owned())),
            },
        }
    }
}

/// Runs one action.
fn perform(app: &AppHandle, action: Action) {
    match action {
        Action::OpenWindow => {
            if let Err(error) = open_window(app) {
                eprintln!("could not open the window: {error}");
            }
        }
        Action::CloseWindow => {
            tell_window(app, Message::Close);
        }
        Action::SetTheme(theme) => {
            set_theme(app, theme);
            tell_window(app, Message::Theme(theme));
        }
        Action::ToggleVpn(profile) => vpn::toggle(app, profile),
        Action::Quit => app.exit(0),
    }
}

/// The folder of the app's own files when the app had the name TinyTunl.
const OLD_CONFIG_DIR: &str = "dev.tinytunl.mvp";

/// Moves the files of the app from its old folder to `new_dir`, so a person who had TinyTunl
/// keeps the theme and the domain changes. It does nothing when `new_dir` is there already.
///
/// Example: `~/Library/Application Support/dev.tinytunl.mvp` becomes `.../dev.warren.mvp`.
// shortcut: only for people who had TinyTunl, remove when no teammate has it installed.
fn move_old_config(new_dir: &Path) {
    let Some(old_dir) = new_dir.parent().map(|parent| parent.join(OLD_CONFIG_DIR)) else {
        return;
    };
    if old_dir.is_dir() && !new_dir.exists() {
        if let Err(error) = fs::rename(&old_dir, new_dir) {
            eprintln!("could not move the files of TinyTunl: {error}");
        }
    }
}

/// Gives the file that keeps the theme between launches.
fn theme_file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("theme"))
}

/// Gives the saved theme setting. On first launch there is none, so the app follows the system.
fn load_theme(app: &AppHandle) -> ThemeMode {
    let saved = theme_file(app).and_then(|path| fs::read_to_string(path).ok());
    saved
        .as_deref()
        .and_then(ThemeMode::parse)
        .unwrap_or(ThemeMode::System)
}

/// Makes `theme` the theme setting of the tray menu and saves it. It does not tell the window
/// process.
fn set_theme(app: &AppHandle, theme: ThemeMode) {
    *app.state::<TrayState>().theme.lock().unwrap() = theme;
    app.set_theme(theme.theme());
    refresh_menu(app);
    if let Some(path) = theme_file(app) {
        let saved = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&path, theme.to_string()));
        if let Err(error) = saved {
            eprintln!("could not save the theme: {error}");
        }
    }
}

/// Sends a message to the window process. It gives `false` when no window process took it.
pub fn tell_window(app: &AppHandle, message: Message) -> bool {
    let state = app.state::<TrayState>();
    let mut window_process = state.window_process.lock().unwrap();
    window_process.as_mut().is_some_and(|process| {
        writeln!(process.messages, "{message}")
            .and_then(|()| process.messages.flush())
            .is_ok()
    })
}

/// True while a window process runs.
pub fn window_is_open(app: &AppHandle) -> bool {
    app.state::<TrayState>()
        .window_process
        .lock()
        .unwrap()
        .is_some()
}

/// Stops the window process, if there is one, and waits until it is gone.
fn stop_window_process(app: &AppHandle) {
    let stopped = app
        .state::<TrayState>()
        .window_process
        .lock()
        .unwrap()
        .take();
    if let Some(mut process) = stopped {
        let _ = process.child.kill();
        let _ = process.child.wait();
    }
}

/// Brings the window to the front. It starts the window process if none runs.
fn open_window(app: &AppHandle) -> std::io::Result<()> {
    if tell_window(app, Message::Focus) {
        return Ok(());
    }
    stop_window_process(app);

    let theme = *app.state::<TrayState>().theme.lock().unwrap();
    let mut child = Command::new(std::env::current_exe()?)
        .args(["--window", &theme.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let child_id = child.id();
    let messages = child.stdin.take().expect("the pipe was requested above");
    let replies = child.stdout.take().expect("the pipe was requested above");
    *app.state::<TrayState>().window_process.lock().unwrap() =
        Some(WindowProcess { child, messages });
    // The window shows what is known now, and gets the fresh state when the helper answers.
    tell_window(app, Message::Vpn(vpn::view_json(app)));
    vpn::refresh(app);

    let app = app.clone();
    std::thread::spawn(move || {
        for line in BufReader::new(replies).lines().map_while(Result::ok) {
            match Message::parse(&line) {
                Some(Message::Theme(theme)) => {
                    let handle = app.clone();
                    let _ = app.run_on_main_thread(move || set_theme(&handle, theme));
                }
                Some(Message::Vpn(command)) => vpn::handle_command(&app, &command),
                _ => {}
            }
        }
        // The pipe closed, so the window process ended. Forget it, unless a newer one took its place.
        let state = app.state::<TrayState>();
        let mut window_process = state.window_process.lock().unwrap();
        if window_process
            .as_ref()
            .is_some_and(|process| process.child.id() == child_id)
            && let Some(mut ended) = window_process.take()
        {
            let _ = ended.child.wait();
        }
        drop(window_process);
        vpn::close_link_if_idle(&app);
    });
    Ok(())
}

/// Reads action names from standard input, one for each line, and runs them.
/// It passes `eval <script>` lines to the window process, and runs `vpn <command>` lines as the
/// window would send them.
/// Tests and the memory benchmark use this, so they do not need to click on the screen.
fn listen_for_automation(app: AppHandle) {
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Some(action) = Action::parse(&line) {
                let handle = app.clone();
                let _ = app.run_on_main_thread(move || perform(&handle, action));
                continue;
            }
            match Message::parse(&line) {
                Some(script @ Message::Eval(_)) => {
                    tell_window(&app, script);
                }
                Some(Message::Vpn(command)) => vpn::handle_command(&app, &command),
                _ => {}
            }
        }
    });
}

/// The place of the first VPN line in the tray menu. "Open Warren", "Theme" and a separator are
/// above it.
const VPN_POSITION: usize = 3;

/// The tray menu and the items in it that change.
///
/// The app keeps one menu and changes it in place. A new menu for each change would close the
/// menu while the user looks at it, because macOS closes an open menu when the old one is dropped.
struct TrayMenu {
    menu: Menu<Wry>,
    themes: Vec<(ThemeMode, CheckMenuItem<Wry>)>,
    /// The line that the menu shows when there are no profiles.
    vpn_note: MenuItem<Wry>,
    /// The profiles that the menu shows, by id. When it is empty, the menu shows `vpn_note`.
    profiles: Mutex<Vec<(String, CheckMenuItem<Wry>)>>,
}

impl TrayMenu {
    /// Makes the menu with no profiles and no theme checked. `update` fills these in.
    fn new(app: &AppHandle) -> tauri::Result<Self> {
        let no_key = None::<&str>;
        let menu = Menu::new(app)?;
        menu.append(&MenuItem::with_id(
            app,
            "open-window",
            "Open Warren",
            true,
            no_key,
        )?)?;
        let theme_menu = Submenu::new(app, "Theme", true)?;
        let mut themes = Vec::new();
        for (theme, label) in [
            (ThemeMode::System, "System"),
            (ThemeMode::Light, "Light"),
            (ThemeMode::Dark, "Dark"),
        ] {
            let id = format!("{THEME_PREFIX}{theme}");
            let item = CheckMenuItem::with_id(app, id, label, true, false, no_key)?;
            theme_menu.append(&item)?;
            themes.push((theme, item));
        }
        menu.append(&theme_menu)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;

        let vpn_note = MenuItem::with_id(app, "vpn-note", NO_PROFILES, false, no_key)?;
        menu.append(&vpn_note)?;

        menu.append(&PredefinedMenuItem::separator(app)?)?;
        menu.append(&MenuItem::with_id(
            app,
            "quit",
            "Quit Warren",
            true,
            no_key,
        )?)?;
        Ok(Self {
            menu,
            themes,
            vpn_note,
            profiles: Mutex::new(Vec::new()),
        })
    }

    /// Shows the current theme setting and VPN state.
    ///
    /// It sets each check mark, also when the state did not change, because a click on an item
    /// changes its check mark by itself.
    fn update(&self, app: &AppHandle) -> tauri::Result<()> {
        let current_theme = *app.state::<TrayState>().theme.lock().unwrap();
        for (theme, item) in &self.themes {
            item.set_checked(*theme == current_theme)?;
        }

        let (problem, profiles) = vpn::menu_entries(app);
        self.vpn_note
            .set_text(problem.as_deref().unwrap_or(NO_PROFILES))?;
        let mut shown = self.profiles.lock().unwrap();
        if !shown
            .iter()
            .map(|(id, _)| id)
            .eq(profiles.iter().map(|(id, _)| id))
        {
            self.replace_profiles(app, &mut shown, &profiles)?;
        }
        for ((_, item), (id, status)) in shown.iter().zip(&profiles) {
            item.set_text(profile_label(id, status))?;
            item.set_checked(status.is_active())?;
        }
        Ok(())
    }

    /// Replaces the VPN lines, for when a profile comes or goes.
    fn replace_profiles(
        &self,
        app: &AppHandle,
        shown: &mut Vec<(String, CheckMenuItem<Wry>)>,
        profiles: &[(String, Status)],
    ) -> tauri::Result<()> {
        if shown.is_empty() {
            self.menu.remove(&self.vpn_note)?;
        }
        for (_, item) in shown.drain(..) {
            self.menu.remove(&item)?;
        }
        for (id, status) in profiles {
            let item = CheckMenuItem::with_id(
                app,
                format!("{VPN_TOGGLE_PREFIX}{id}"),
                profile_label(id, status),
                true,
                status.is_active(),
                None::<&str>,
            )?;
            self.menu.insert(&item, VPN_POSITION + shown.len())?;
            shown.push((id.clone(), item));
        }
        if shown.is_empty() {
            self.menu.insert(&self.vpn_note, VPN_POSITION)?;
        }
        Ok(())
    }
}

/// Gives the text of one VPN line. Example: "VPN: Util-Server (connected)".
fn profile_label(id: &str, status: &Status) -> String {
    match status {
        Status::Off => format!("VPN: {id}"),
        Status::Connecting => format!("VPN: {id} (connecting…)"),
        Status::Connected => format!("VPN: {id} (connected)"),
        Status::Failed { .. } => format!("VPN: {id} (failed)"),
    }
}

/// Shows the current theme and VPN state in the tray menu. It must run on the main thread.
pub fn refresh_menu(app: &AppHandle) {
    if let Err(error) = app.state::<TrayMenu>().update(app) {
        eprintln!("could not update the tray menu: {error}");
    }
    #[cfg(target_os = "linux")]
    {
        let (_, profiles) = vpn::menu_entries(app);
        let connected: Vec<String> = profiles
            .into_iter()
            .filter(|(_, status)| matches!(status, Status::Connected))
            .map(|(id, _)| id)
            .collect();
        linux_panel::show_connected(app, &connected);
    }
}

/// Makes the tray icon and its menu. `refresh_menu` fills in the menu.
///
/// The icon is a black glyph that fills its whole image (`icons/tray.png`, made from
/// `icons/tray.svg`). As a template image, macOS sizes it to the menu bar and colors it to match
/// light and dark menu bars, like the system icons. The full app icon would look small there,
/// because its tile has a margin and the mark sits inside the tile.
///
/// Linux has no template images, so `linux_panel` picks a white or a black glyph and swaps it
/// when the desktop turns light or dark. While a tunnel is connected, the rabbit turns green.
fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    let icon = tauri::include_image!("icons/tray.png");
    #[cfg(target_os = "linux")]
    let icon = linux_panel::start();
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let icon = tauri::include_image!("icons/tray-linux.png");
    let tray_menu = TrayMenu::new(app)?;
    TrayIconBuilder::with_id(TRAY_ID)
        .menu(&tray_menu.menu)
        .icon(icon)
        .icon_as_template(true)
        .tooltip("Warren")
        .on_menu_event(|app, event| {
            if let Some(action) = Action::parse(event.id.as_ref()) {
                perform(app, action);
            }
        })
        .build(app)?;
    app.manage(tray_menu);
    #[cfg(target_os = "linux")]
    linux_panel::follow(app);
    Ok(())
}

/// The color of the Linux panel that shows the tray icon.
///
/// The desktop's light or dark setting comes from the XDG desktop portal
/// (`org.freedesktop.appearance` `color-scheme`: 1 is dark, 2 is light). KDE Plasma's panel
/// follows it. The GNOME top bar is dark in light and dark mode, so GNOME always gets the white
/// glyph. With no portal, or no preference, the glyph is white, as before.
#[cfg(target_os = "linux")]
mod linux_panel {
    use gtk::{
        gio::{self, prelude::*},
        glib::Variant,
    };
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    use tauri::{AppHandle, image::Image};

    use super::TRAY_ID;

    /// True while the panel is light.
    static LIGHT: AtomicBool = AtomicBool::new(false);
    /// True while at least one VPN tunnel is connected.
    static CONNECTED: AtomicBool = AtomicBool::new(false);

    const PORTAL: &str = "org.freedesktop.portal.Desktop";
    const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
    const SETTINGS: &str = "org.freedesktop.portal.Settings";
    const APPEARANCE: &str = "org.freedesktop.appearance";
    const PREFER_LIGHT: u32 = 2;

    /// Reads the panel color and gives the first glyph. Example: the black glyph on KDE
    /// Plasma with the Breeze light theme.
    pub fn start() -> Image<'static> {
        LIGHT.store(
            !on_gnome() && read_color_scheme() == Some(PREFER_LIGHT),
            Relaxed,
        );
        glyph()
    }

    /// The white glyph for a dark panel, the black one for a light panel. The rabbit is green
    /// while a tunnel is connected.
    fn glyph() -> Image<'static> {
        match (LIGHT.load(Relaxed), CONNECTED.load(Relaxed)) {
            (false, false) => tauri::include_image!("icons/tray-linux.png"),
            (false, true) => tauri::include_image!("icons/tray-linux-connected.png"),
            (true, false) => tauri::include_image!("icons/tray-linux-black.png"),
            (true, true) => tauri::include_image!("icons/tray-linux-black-connected.png"),
        }
    }

    /// Shows whether a tunnel is connected: the green rabbit, and the profile names in the
    /// tooltip. It changes the tray only when the state changes. Example: `["Util-Server"]`
    /// gives the tooltip "Warren: connected to Util-Server".
    pub fn show_connected(app: &AppHandle, profiles: &[String]) {
        let connected = !profiles.is_empty();
        if CONNECTED.swap(connected, Relaxed) == connected {
            return;
        }
        let Some(tray) = app.tray_by_id(TRAY_ID) else {
            return;
        };
        let _ = tray.set_icon(Some(glyph()));
        let tooltip = if connected {
            format!("Warren: connected to {}", profiles.join(", "))
        } else {
            "Warren".to_owned()
        };
        let _ = tray.set_tooltip(Some(tooltip));
    }

    /// Swaps the glyph each time the desktop turns light or dark. It must run on the main
    /// thread: the portal's signal arrives on that thread's GLib loop, where the tray lives too.
    pub fn follow(app: &AppHandle) {
        if on_gnome() {
            return;
        }
        let Ok(bus) = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) else {
            return;
        };
        let app = app.clone();
        // The subscription lasts as long as the process. Nothing unsubscribes it.
        bus.signal_subscribe(
            Some(PORTAL),
            Some(SETTINGS),
            Some("SettingChanged"),
            Some(PORTAL_PATH),
            Some(APPEARANCE),
            gio::DBusSignalFlags::NONE,
            move |_, _, _, _, _, parameters| {
                let Some((_, key, value)) = parameters.get::<(String, String, Variant)>() else {
                    return;
                };
                if key == "color-scheme"
                    && let Some(tray) = app.tray_by_id(TRAY_ID)
                {
                    LIGHT.store(value.get::<u32>() == Some(PREFER_LIGHT), Relaxed);
                    let _ = tray.set_icon(Some(glyph()));
                }
            },
        );
    }

    fn on_gnome() -> bool {
        std::env::var("XDG_CURRENT_DESKTOP")
            .is_ok_and(|desktops| desktops.split(':').any(|desktop| desktop == "GNOME"))
    }

    /// The portal's `color-scheme`: 0 no preference, 1 dark, 2 light. None without a portal.
    fn read_color_scheme() -> Option<u32> {
        let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE).ok()?;
        let reply = bus
            .call_sync(
                Some(PORTAL),
                PORTAL_PATH,
                SETTINGS,
                "ReadOne",
                Some(&(APPEARANCE, "color-scheme").to_variant()),
                None,
                gio::DBusCallFlags::NONE,
                1000,
                gio::Cancellable::NONE,
            )
            .ok()?;
        reply.get::<(Variant,)>()?.0.get::<u32>()
    }
}

/// Runs the tray process until the user quits. With `open_at_start` it also opens the window.
pub fn run(context: tauri::Context, open_at_start: bool) {
    let app = tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle();
            #[cfg(target_os = "macos")]
            handle.set_activation_policy(tauri::ActivationPolicy::Accessory)?;

            app.manage(TrayState {
                theme: Mutex::new(ThemeMode::System),
                window_process: Mutex::new(None),
            });
            // Before anything reads the saved files.
            if let Ok(config_dir) = handle.path().app_config_dir() {
                move_old_config(&config_dir);
            }
            app.manage(vpn::load(handle));
            build_tray(handle)?;
            set_theme(handle, load_theme(handle));
            // One question at start, so the menu lists the profiles. The link closes again when
            // no tunnel runs.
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
        // This process has no windows, so "the last window closed" must never stop it.
        // Only Quit, which gives an exit code, stops the app.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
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
