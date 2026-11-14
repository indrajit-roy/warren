//! The tray process side of the VPN.
//!
//! It owns the VPN settings: the company's domain list and the user's changes to it. It also owns
//! the link to the root helper, which runs the tunnels. The tray menu and the window both read
//! the VPN state from here.

use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, Shutdown},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    process::Command as Process,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use vpn_helper::{
    net::parse_domain,
    protocol::{Event, ProfileState, Request, SOCKET_PATH, Status},
};

use crate::{protocol::Message, tray};

/// The VPN state of the tray process.
#[derive(Default)]
pub struct Vpn {
    /// The open socket to the helper. It is open only while a tunnel runs or the window is open,
    /// so the helper can stop when nobody needs it.
    link: Mutex<Option<UnixStream>>,
    /// Counts the links, so the reader of an old link does not close a newer one.
    link_number: AtomicU64,
    /// Requests that have no answer yet. The link must stay open until they have one.
    unanswered: AtomicU64,
    profiles: Mutex<Vec<ProfileState>>,
    error: Mutex<Option<String>>,
    overrides: Mutex<HashMap<String, ProfileOverrides>>,
    /// True while the install of the helper runs, so a second click does not start a second one.
    installing: AtomicBool,
}

/// The user's changes to the company domain list of one profile.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
struct ProfileOverrides {
    /// Domains that the user added.
    #[serde(default)]
    added: Vec<String>,
    /// Company domains that the user turned off.
    #[serde(default)]
    disabled: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Source {
    Company,
    User,
}

/// One line of the domain list that the window shows.
#[derive(Serialize, Debug, PartialEq, Clone)]
struct DomainEntry {
    domain: String,
    source: Source,
    enabled: bool,
}

/// What the window shows for one profile.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileView {
    id: String,
    status: Status,
    dns_servers: Vec<Ipv4Addr>,
    skipped_routes: Vec<String>,
    domains: Vec<DomainEntry>,
}

/// The full VPN view. The tray process sends it to the window as one line of JSON.
#[derive(Serialize)]
struct View {
    error: Option<String>,
    profiles: Vec<ProfileView>,
}

/// A command from the window. Example: `{"cmd":"connect","profile":"Util-Server"}`
#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Command {
    Connect {
        profile: String,
    },
    Disconnect {
        profile: String,
    },
    Import {
        name: String,
        config: String,
    },
    /// Replaces the user's changes for one profile.
    SetOverrides {
        profile: String,
        added: Vec<String>,
        disabled: Vec<String>,
    },
}

/// Gives the company's domain list for each profile.
// shortcut: reads a mock file that is built into the app; in production, replace the body with a
// call to the control plane server.
fn fetch_company_domains() -> HashMap<String, Vec<String>> {
    #[derive(Deserialize)]
    struct CompanyConfig {
        profiles: HashMap<String, CompanyProfile>,
    }
    #[derive(Deserialize)]
    struct CompanyProfile {
        domains: Vec<String>,
    }
    let config: CompanyConfig = serde_json::from_str(include_str!("../mock/vpn-domains.json"))
        .expect("the mock file is part of the program and is valid");
    config
        .profiles
        .into_iter()
        .map(|(id, profile)| (id, profile.domains))
        .collect()
}

/// Gives the domain list to show: the company list with the user's changes on top.
/// A new company list keeps the user's changes, because only the difference is saved.
fn domain_entries(company: &[String], overrides: &ProfileOverrides) -> Vec<DomainEntry> {
    let company_entries = company.iter().map(|domain| DomainEntry {
        domain: domain.clone(),
        source: Source::Company,
        enabled: !overrides.disabled.contains(domain),
    });
    let user_entries = overrides
        .added
        .iter()
        .filter(|domain| !company.contains(domain))
        .map(|domain| DomainEntry {
            domain: domain.clone(),
            source: Source::User,
            enabled: true,
        });
    company_entries.chain(user_entries).collect()
}

fn overrides_file(app: &AppHandle) -> Option<PathBuf> {
    let dir = app.path().app_config_dir().ok()?;
    Some(dir.join("vpn-overrides.json"))
}

/// Makes the VPN state and reads the user's saved changes.
pub fn load(app: &AppHandle) -> Vpn {
    let saved = overrides_file(app)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    Vpn {
        overrides: Mutex::new(saved),
        ..Vpn::default()
    }
}

/// Gives the domain list of one profile as the window shows it.
fn entries_for(app: &AppHandle, profile: &str) -> Vec<DomainEntry> {
    let company = fetch_company_domains().remove(profile).unwrap_or_default();
    let vpn = app.state::<Vpn>();
    let overrides = vpn.overrides.lock().unwrap();
    domain_entries(
        &company,
        &overrides.get(profile).cloned().unwrap_or_default(),
    )
}

/// Gives the domains that the DNS rule of a profile must have.
fn domains_in_use(app: &AppHandle, profile: &str) -> Vec<String> {
    entries_for(app, profile)
        .into_iter()
        .filter(|entry| entry.enabled)
        .map(|entry| entry.domain)
        .collect()
}

/// Gives the VPN view as one line of JSON.
pub fn view_json(app: &AppHandle) -> String {
    let vpn = app.state::<Vpn>();
    let profiles = vpn.profiles.lock().unwrap().clone();
    let view = View {
        error: vpn.error.lock().unwrap().clone(),
        profiles: profiles
            .into_iter()
            .map(|profile| ProfileView {
                domains: entries_for(app, &profile.id),
                id: profile.id,
                status: profile.status,
                dns_servers: profile.dns_servers,
                skipped_routes: profile.skipped_routes,
            })
            .collect(),
    };
    serde_json::to_string(&view).expect("the view has only strings and lists")
}

/// Gives what the tray menu shows: a problem, if there is one, and the status of each profile.
pub fn menu_entries(app: &AppHandle) -> (Option<String>, Vec<(String, Status)>) {
    let vpn = app.state::<Vpn>();
    let profiles = vpn.profiles.lock().unwrap();
    (
        vpn.error.lock().unwrap().clone(),
        profiles
            .iter()
            .map(|profile| (profile.id.clone(), profile.status.clone()))
            .collect(),
    )
}

/// Shows the current VPN state in the tray menu and in the window.
fn publish(app: &AppHandle) {
    tray::tell_window(app, Message::Vpn(view_json(app)));
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || tray::refresh_menu(&handle));
}

fn show_error(app: &AppHandle, message: String) {
    *app.state::<Vpn>().error.lock().unwrap() = Some(message);
    publish(app);
}

fn has_active_tunnel(app: &AppHandle) -> bool {
    let vpn = app.state::<Vpn>();
    let profiles = vpn.profiles.lock().unwrap();
    profiles.iter().any(|profile| profile.status.is_active())
}

/// Closes the link to the helper when nobody needs it: no tunnel runs, the window is closed, and
/// each request has its answer. The helper stops by itself some seconds later.
pub fn close_link_if_idle(app: &AppHandle) {
    let vpn = app.state::<Vpn>();
    if has_active_tunnel(app)
        || tray::window_is_open(app)
        || vpn.unanswered.load(Ordering::Relaxed) > 0
    {
        return;
    }
    if let Some(link) = vpn.link.lock().unwrap().take() {
        let _ = link.shutdown(Shutdown::Both);
    }
}

/// Reads the events of one link until the helper or the tray process closes it.
fn read_events(app: AppHandle, link: UnixStream, link_number: u64) {
    for line in BufReader::new(link).lines().map_while(Result::ok) {
        let vpn = app.state::<Vpn>();
        match serde_json::from_str(&line) {
            Ok(Event::State { profiles }) => {
                *vpn.profiles.lock().unwrap() = profiles;
                *vpn.error.lock().unwrap() = None;
            }
            Ok(Event::Error { message }) => *vpn.error.lock().unwrap() = Some(message),
            Ok(Event::Ok) | Err(_) => continue,
        }
        // The helper sends one event for each request, and more when a tunnel changes by itself.
        let _ = vpn
            .unanswered
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
                count.checked_sub(1)
            });
        publish(&app);
        close_link_if_idle(&app);
    }
    let vpn = app.state::<Vpn>();
    if vpn.link_number.load(Ordering::Relaxed) == link_number {
        let helper_went_away = vpn.link.lock().unwrap().take().is_some();
        vpn.unanswered.store(0, Ordering::Relaxed);
        // A new helper removes the tunnels of the old one, so ask it for the true state.
        if helper_went_away {
            refresh(&app);
        }
    }
}

/// Sends one request to the helper. It opens the link first if it is closed.
fn send(app: &AppHandle, request: &Request) {
    let vpn = app.state::<Vpn>();
    let mut line = serde_json::to_string(request).expect("requests have only strings and lists");
    line.push('\n');

    let mut link = vpn.link.lock().unwrap();
    if link.is_none() {
        let opened =
            UnixStream::connect(SOCKET_PATH).and_then(|stream| Ok((stream.try_clone()?, stream)));
        let Ok((for_reading, stream)) = opened else {
            drop(link);
            return show_error(
                app,
                "The VPN is not set up. Import a profile in the window to set it up.".to_owned(),
            );
        };
        let link_number = vpn.link_number.fetch_add(1, Ordering::Relaxed) + 1;
        let handle = app.clone();
        std::thread::spawn(move || read_events(handle, for_reading, link_number));
        *link = Some(stream);
    }
    vpn.unanswered.fetch_add(1, Ordering::Relaxed);
    let sent = link
        .as_mut()
        .is_some_and(|stream| stream.write_all(line.as_bytes()).is_ok());
    if !sent {
        link.take();
        drop(link);
        show_error(
            app,
            "The link to the VPN helper broke. Try again.".to_owned(),
        );
    }
}

const INSTALLED_HELPER: &str = "/Library/PrivilegedHelperTools/dev.controlplane.vpnd";
const INSTALLED_OPENVPN: &str = "/Library/Application Support/ControlPlane/bin/openvpn";

/// True when the two files exist and have the same content.
fn same_content(first: &Path, second: &Path) -> bool {
    let (Ok(mut first), Ok(mut second)) = (fs::File::open(first), fs::File::open(second)) else {
        return false;
    };
    let same_length = matches!(
        (first.metadata(), second.metadata()),
        (Ok(first), Ok(second)) if first.len() == second.len()
    );
    let (mut first_part, mut second_part) = ([0; 64 * 1024], [0; 64 * 1024]);
    same_length
        && loop {
            match (first.read(&mut first_part), second.read(&mut second_part)) {
                (Ok(0), Ok(0)) => break true,
                (Ok(length), Ok(other)) if length == other => {
                    if first_part[..length] != second_part[..length] {
                        break false;
                    }
                }
                _ => break false,
            }
        }
}

/// Gives the folder in the app bundle that has the helper, OpenVPN and the install script.
/// It gives `None` for a run with no bundle (a developer run), and then nothing is installed.
fn bundled_vpn_parts(app: &AppHandle) -> Option<PathBuf> {
    let parts = app.path().resource_dir().ok()?.join("vpn");
    parts
        .join("install_vpn_helper.sh")
        .is_file()
        .then_some(parts)
}

/// True when the installed helper and OpenVPN are the ones that this app version ships.
fn helper_is_current(parts: &Path) -> bool {
    Path::new(SOCKET_PATH).exists()
        && same_content(
            &parts.join("control-plane-vpnd"),
            Path::new(INSTALLED_HELPER),
        )
        && same_content(&parts.join("openvpn"), Path::new(INSTALLED_OPENVPN))
}

/// Installs the helper from the app bundle. macOS shows its admin password dialog for this.
fn install_helper(parts: &Path) -> Result<(), String> {
    // shortcut: root runs a script from the app bundle, which the user can change; replace with the
    // system's helper registration when the app has an Apple developer signature.
    let output = Process::new("/usr/bin/osascript")
        .args([
            "-e",
            "on run arguments",
            "-e",
            r#"do shell script "/bin/bash " & quoted form of item 1 of arguments with prompt "Control Plane needs to install its VPN helper." with administrator privileges"#,
            "-e",
            "end run",
        ])
        .arg(parts.join("install_vpn_helper.sh"))
        .output()
        .map_err(|error| format!("Could not start the install of the VPN helper: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let reason = String::from_utf8_lossy(&output.stderr);
        Err(format!(
            "The VPN helper was not installed: {}",
            reason.lines().last().unwrap_or("no reason given").trim()
        ))
    }
}

/// Runs a VPN action that needs the helper. It first installs the helper when it is missing or
/// from an older app version. The install waits for the user, so it runs off the main thread.
fn with_helper(app: &AppHandle, action: impl FnOnce(&AppHandle) + Send + 'static) {
    let Some(parts) = bundled_vpn_parts(app).filter(|parts| !helper_is_current(parts)) else {
        return action(app);
    };
    if app.state::<Vpn>().installing.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let installed = install_helper(&parts);
        let vpn = app.state::<Vpn>();
        vpn.installing.store(false, Ordering::Relaxed);
        match installed {
            Ok(()) => {
                // The old helper is gone, and a link to it is dead.
                if let Some(link) = vpn.link.lock().unwrap().take() {
                    let _ = link.shutdown(Shutdown::Both);
                }
                *vpn.error.lock().unwrap() = None;
                action(&app);
            }
            Err(problem) => show_error(&app, problem),
        }
    });
}

/// Asks the helper for the current state. The answer arrives as an event.
pub fn refresh(app: &AppHandle) {
    send(app, &Request::Status);
}

fn connect(app: &AppHandle, profile: String) {
    with_helper(app, move |app| {
        let domains = domains_in_use(app, &profile);
        send(app, &Request::Connect { profile, domains });
    });
}

/// Turns a profile on when it is off, and off when it is on. The tray menu uses this.
pub fn toggle(app: &AppHandle, profile: String) {
    let is_active = {
        let vpn = app.state::<Vpn>();
        let profiles = vpn.profiles.lock().unwrap();
        profiles
            .iter()
            .any(|known| known.id == profile && known.status.is_active())
    };
    if is_active {
        send(app, &Request::Disconnect { profile });
    } else {
        connect(app, profile);
    }
}

/// Saves the user's changes to the domain list of one profile, and applies them at once.
fn set_overrides(app: &AppHandle, profile: String, added: Vec<String>, disabled: Vec<String>) {
    let checked =
        |domains: Vec<String>| domains.iter().map(|domain| parse_domain(domain)).collect();
    let (added, disabled): (Vec<String>, Vec<String>) = match (checked(added), checked(disabled)) {
        (Ok(added), Ok(disabled)) => (added, disabled),
        (Err(problem), _) | (_, Err(problem)) => return show_error(app, problem),
    };

    let vpn = app.state::<Vpn>();
    let saved = {
        let mut overrides = vpn.overrides.lock().unwrap();
        if added.is_empty() && disabled.is_empty() {
            overrides.remove(&profile);
        } else {
            overrides.insert(profile.clone(), ProfileOverrides { added, disabled });
        }
        serde_json::to_string_pretty(&*overrides).expect("overrides have only strings and lists")
    };
    if let Some(path) = overrides_file(app) {
        let written = path
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&path, saved));
        if let Err(error) = written {
            return show_error(app, format!("Could not save the domain list: {error}"));
        }
    }
    *vpn.error.lock().unwrap() = None;
    publish(app);

    let domains = domains_in_use(app, &profile);
    send(app, &Request::SetDomains { profile, domains });
}

/// Runs one command from the window. `json` is one `Command` as JSON.
pub fn handle_command(app: &AppHandle, json: &str) {
    match serde_json::from_str(json) {
        Ok(Command::Connect { profile }) => connect(app, profile),
        Ok(Command::Disconnect { profile }) => send(app, &Request::Disconnect { profile }),
        Ok(Command::Import { name, config }) => with_helper(app, move |app| {
            send(app, &Request::Import { name, config });
        }),
        Ok(Command::SetOverrides {
            profile,
            added,
            disabled,
        }) => set_overrides(app, profile, added, disabled),
        Err(error) => show_error(app, format!("The VPN command is not valid: {error}")),
    }
}

/// Stops all tunnels and waits a short time until they are gone. Quit uses this.
pub fn disconnect_all(app: &AppHandle) {
    let active: Vec<String> = {
        let vpn = app.state::<Vpn>();
        let profiles = vpn.profiles.lock().unwrap();
        profiles
            .iter()
            .filter(|profile| profile.status.is_active())
            .map(|profile| profile.id.clone())
            .collect()
    };
    for profile in active {
        send(app, &Request::Disconnect { profile });
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    while has_active_tunnel(app) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(entries: &[DomainEntry]) -> Vec<(&str, Source, bool)> {
        entries
            .iter()
            .map(|entry| (entry.domain.as_str(), entry.source, entry.enabled))
            .collect()
    }

    #[test]
    fn same_content_is_true_only_for_equal_files() {
        let dir = std::env::temp_dir().join(format!("control-plane-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = |name: &str, content: &[u8]| {
            let path = dir.join(name);
            fs::write(&path, content).unwrap();
            path
        };
        let big = vec![7; 200_000];
        let mut changed = big.clone();
        changed[150_000] = 8;
        let first = file("first", &big);
        assert!(same_content(&first, &file("equal", &big)));
        assert!(!same_content(&first, &file("changed", &changed)));
        assert!(!same_content(&first, &file("short", &big[..100])));
        assert!(!same_content(&first, &dir.join("missing")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_list_is_the_company_list_with_the_user_changes_on_top() {
        let company = ["a.corp.com".to_owned(), "b.corp.com".to_owned()];
        let overrides = ProfileOverrides {
            added: vec!["mine.dev".to_owned(), "a.corp.com".to_owned()],
            disabled: vec!["b.corp.com".to_owned(), "gone.corp.com".to_owned()],
        };
        assert_eq!(
            names(&domain_entries(&company, &overrides)),
            [
                ("a.corp.com", Source::Company, true),
                ("b.corp.com", Source::Company, false),
                ("mine.dev", Source::User, true),
            ]
        );
    }

    #[test]
    fn a_new_company_list_keeps_the_user_changes() {
        let overrides = ProfileOverrides {
            added: vec!["mine.dev".to_owned()],
            disabled: vec!["b.corp.com".to_owned()],
        };
        let newer = ["b.corp.com".to_owned(), "c.corp.com".to_owned()];
        assert_eq!(
            names(&domain_entries(&newer, &overrides)),
            [
                ("b.corp.com", Source::Company, false),
                ("c.corp.com", Source::Company, true),
                ("mine.dev", Source::User, true),
            ]
        );
    }

    #[test]
    fn the_mock_company_list_is_valid() {
        let company = fetch_company_domains();
        assert!(
            company
                .values()
                .flatten()
                .all(|domain| parse_domain(domain).as_deref() == Ok(domain))
        );
    }
}
