//! The tray process side of the VPN.
//!
//! It owns the VPN settings: the company's domain list and the user's changes to it. It also owns
//! the link to the root helper, which runs the tunnels. The tray menu and the window both read
//! the VPN state from here.

use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, Shutdown},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    process::{Command as Process, Stdio},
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
    profile::{profile_id, validate},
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
    /// True while the download of the profiles of a link runs.
    importing: AtomicBool,
}

/// The user's changes to the company domain list of one profile.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
struct ProfileOverrides {
    /// Domains that the user added.
    #[serde(default)]
    added: Vec<String>,
    /// Domains that the user turned off: company domains, or domains that the user added.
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
    /// True while the download of the profiles of a link runs.
    importing: bool,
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
    /// Imports each profile of a Pritunl link, for example `pritunl://vpn.example.com/ku/AbCd`.
    ImportLink {
        link: String,
    },
    Remove {
        profile: String,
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
            enabled: !overrides.disabled.contains(domain),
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
        importing: vpn.importing.load(Ordering::Relaxed),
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

#[cfg(target_os = "macos")]
const INSTALLED_HELPER: &str = "/Library/PrivilegedHelperTools/dev.tinytunl.vpnd";
#[cfg(target_os = "macos")]
const INSTALLED_OPENVPN: &str = "/Library/Application Support/TinyTunl/bin/openvpn";
/// On Linux the helper uses the OpenVPN of the system package, so the app ships only the helper.
#[cfg(target_os = "linux")]
const INSTALLED_HELPER: &str = "/usr/local/libexec/tinytunl-vpnd";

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

/// True when the installed helper (and on macOS, OpenVPN) are the ones that this app version ships.
fn helper_is_current(parts: &Path) -> bool {
    let helper_is_current = Path::new(SOCKET_PATH).exists()
        && same_content(&parts.join("tinytunl-vpnd"), Path::new(INSTALLED_HELPER));
    #[cfg(target_os = "macos")]
    let helper_is_current =
        helper_is_current && same_content(&parts.join("openvpn"), Path::new(INSTALLED_OPENVPN));
    helper_is_current
}

/// Installs the helper from the app package. polkit shows its admin password dialog for this.
/// The package puts the script in a folder that only root can change.
#[cfg(target_os = "linux")]
fn install_helper(parts: &Path) -> Result<(), String> {
    let output = Process::new("/usr/bin/pkexec")
        .arg("/bin/bash")
        .arg(parts.join("install_vpn_helper.sh"))
        .output()
        .map_err(|error| format!("Could not start the install of the VPN helper: {error}"))?;
    // pkexec ends with 126 when the user closes the dialog, and with 127 when it cannot get
    // permission. Other codes come from the script.
    match output.status.code() {
        Some(0) => Ok(()),
        Some(126) => {
            Err("The VPN helper was not installed: you closed the password dialog.".to_owned())
        }
        _ => {
            // The script writes its own reasons to standard output. pkexec and the commands that
            // the script runs write to standard error.
            let outputs =
                [&output.stdout, &output.stderr].map(|bytes| String::from_utf8_lossy(bytes));
            let reason = outputs
                .iter()
                .find_map(|text| text.lines().rev().find(|line| !line.trim().is_empty()))
                .unwrap_or("no reason given");
            Err(format!(
                "The VPN helper was not installed: {}",
                reason.trim()
            ))
        }
    }
}

/// Installs the helper from the app bundle. macOS shows its admin password dialog for this.
#[cfg(target_os = "macos")]
fn install_helper(parts: &Path) -> Result<(), String> {
    // shortcut: root runs a script from the app bundle, which the user can change; replace with the
    // system's helper registration when the app has an Apple developer signature.
    let output = Process::new("/usr/bin/osascript")
        .args([
            "-e",
            "on run arguments",
            "-e",
            r#"do shell script "/bin/bash " & quoted form of item 1 of arguments with prompt "TinyTunl needs to install its VPN helper." with administrator privileges"#,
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

/// Removes a saved profile and the user's changes to its domain list.
fn remove(app: &AppHandle, profile: String) {
    let is_active = {
        let vpn = app.state::<Vpn>();
        let profiles = vpn.profiles.lock().unwrap();
        profiles
            .iter()
            .any(|known| known.id == profile && known.status.is_active())
    };
    if is_active {
        return show_error(app, format!("Disconnect {profile} before you remove it."));
    }
    set_overrides(app, profile.clone(), Vec::new(), Vec::new());
    send(app, &Request::Remove { profile });
}

/// Changes a Pritunl profile link into the address that gives the profiles as JSON.
/// Example: `pritunl://vpn.example.com/ku/AbCd` gives `https://vpn.example.com/ku/AbCd`.
fn profile_link_address(link: &str) -> Result<String, String> {
    let link = link.trim();
    let rest = link
        .strip_prefix("pritunl://")
        .or_else(|| link.strip_prefix("https://"))
        .ok_or("The link must start with pritunl:// or https://")?;
    // The address goes into one line of curl settings, so it must not end the quotes of that line.
    let is_safe = !rest.is_empty()
        && rest
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && byte != b'"' && byte != b'\\');
    if !is_safe {
        return Err("The link has a character that a link cannot have.".to_owned());
    }
    // A `/k/` link opens a page for a person. The same key with `/ku/` gives the profiles as JSON.
    Ok(format!("https://{}", rest.replacen("/k/", "/ku/", 1)))
}

/// Gives the name for a profile from a link: the server name in the Pritunl header of the profile,
/// or the file name. Each character that a profile name cannot have becomes a hyphen.
/// Example: a header with `"server": "Staging Server"` gives `Staging-Server`.
fn linked_profile_name(file_name: &str, config: &str) -> String {
    #[derive(Deserialize)]
    struct Header {
        server: String,
    }
    // Pritunl starts a profile with its details as JSON, with `#` before each line.
    let header: String = config
        .lines()
        .map_while(|line| line.strip_prefix('#'))
        .collect();
    let name = serde_json::from_str::<Header>(&header)
        .map(|header| header.server)
        .unwrap_or_else(|_| file_name.trim_end_matches(".ovpn").to_owned());
    name.trim()
        .chars()
        .take(40)
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            }
        })
        .collect()
}

/// Reads the answer of a Pritunl link and checks each profile in it. The answer is JSON that
/// gives the profile text for each file name. It gives each profile as (name, text).
fn linked_profiles(answer: &str) -> Result<Vec<(String, String)>, String> {
    let files: BTreeMap<String, String> = serde_json::from_str(answer)
        .map_err(|_| "The link did not give VPN profiles. Get a new link and try again.")?;
    if files.is_empty() {
        return Err("The link gave no VPN profiles.".to_owned());
    }
    let mut profiles = Vec::new();
    let mut problems = Vec::new();
    for (file_name, config) in files {
        let name = linked_profile_name(&file_name, &config);
        match profile_id(&name).and_then(|_| validate(&config)) {
            Ok(()) => profiles.push((name, config)),
            Err(problem) => problems.push(format!("{file_name}: {problem}")),
        }
    }
    // One bad profile stops the import, so the user sees one clear result.
    if problems.is_empty() {
        Ok(profiles)
    } else {
        Err(format!("Nothing was imported. {}", problems.join("; ")))
    }
}

/// Downloads the answer of a Pritunl link with the `curl` of the system, which checks the server's
/// certificate against the system's list.
fn download_link(address: &str) -> Result<String, String> {
    let failed = |reason: String| format!("Could not get the profiles from the link: {reason}");
    let mut curl = Process::new("/usr/bin/curl")
        .args(["--silent", "--show-error", "--fail", "--proto", "=https"])
        .args(["--max-time", "30", "--max-filesize", "1000000"])
        .args(["--user-agent", "pritunl", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| failed(error.to_string()))?;
    // The link is a secret, and other users can see the arguments of a process. So curl reads it
    // from its input.
    if let Some(mut input) = curl.stdin.take() {
        let _ = writeln!(input, "url = \"{address}\"");
    }
    let output = curl
        .wait_with_output()
        .map_err(|error| failed(error.to_string()))?;
    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|_| failed("the answer is not text".to_owned()))
    } else {
        let reason = String::from_utf8_lossy(&output.stderr);
        Err(failed(
            // The first line has the reason. For a certificate problem, curl adds lines of advice.
            reason
                .lines()
                .next()
                .unwrap_or("no reason given")
                .trim_start_matches("curl: ")
                .to_owned(),
        ))
    }
}

/// Imports each profile of a Pritunl link. The download can take time, so it runs off the main
/// thread, and the view says that an import runs.
fn import_link(app: &AppHandle, link: &str) {
    let address = match profile_link_address(link) {
        Ok(address) => address,
        Err(problem) => return show_error(app, problem),
    };
    let vpn = app.state::<Vpn>();
    if vpn.importing.swap(true, Ordering::Relaxed) {
        return;
    }
    *vpn.error.lock().unwrap() = None;
    publish(app);

    let app = app.clone();
    std::thread::spawn(move || {
        let profiles = download_link(&address).and_then(|answer| linked_profiles(&answer));
        let vpn = app.state::<Vpn>();
        vpn.importing.store(false, Ordering::Relaxed);
        match profiles {
            Ok(profiles) => {
                publish(&app);
                with_helper(&app, move |app| {
                    for (name, config) in profiles {
                        send(app, &Request::Import { name, config });
                    }
                });
            }
            Err(problem) => show_error(&app, problem),
        }
    });
}

/// Runs one command from the window. `json` is one `Command` as JSON.
pub fn handle_command(app: &AppHandle, json: &str) {
    match serde_json::from_str(json) {
        Ok(Command::Connect { profile }) => connect(app, profile),
        Ok(Command::Disconnect { profile }) => send(app, &Request::Disconnect { profile }),
        Ok(Command::Import { name, config }) => with_helper(app, move |app| {
            send(app, &Request::Import { name, config });
        }),
        Ok(Command::ImportLink { link }) => import_link(app, &link),
        Ok(Command::Remove { profile }) => remove(app, profile),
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
        let dir = std::env::temp_dir().join(format!("tinytunl-test-{}", std::process::id()));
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
    fn the_user_can_turn_off_a_domain_that_the_user_added() {
        let overrides = ProfileOverrides {
            added: vec!["mine.dev".to_owned(), "other.dev".to_owned()],
            disabled: vec!["mine.dev".to_owned()],
        };
        assert_eq!(
            names(&domain_entries(&[], &overrides)),
            [
                ("mine.dev", Source::User, false),
                ("other.dev", Source::User, true),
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
    fn a_pritunl_link_becomes_the_https_address_of_its_json() {
        let address = "https://vpn.example.com/ku/AbCd";
        assert_eq!(
            profile_link_address(" pritunl://vpn.example.com/ku/AbCd\n").unwrap(),
            address
        );
        assert_eq!(
            profile_link_address("https://vpn.example.com/k/AbCd").unwrap(),
            address
        );
        for bad in [
            "",
            "http://vpn.example.com/ku/x",
            "pritunl://",
            "https://a/ku/x\" -o \"/tmp/f",
            "file:///etc/passwd",
        ] {
            assert!(
                profile_link_address(bad).is_err(),
                "{bad:?} must be refused"
            );
        }
    }

    #[test]
    fn the_profiles_of_a_link_get_the_server_name_and_the_profile_check() {
        let body = "client\ndev tun\nremote vpn.example.com 1194 udp\n";
        let with_header =
            format!("#{{\n#\t\"user\": \"me\",\n#\t\"server\": \"Staging Server\"\n#}}\n{body}");
        let answer = |second: &str| {
            serde_json::json!({"org_me_staging.ovpn": with_header, "org_me_util.ovpn": second})
                .to_string()
        };
        assert_eq!(
            linked_profiles(&answer(body)).unwrap(),
            [
                ("Staging-Server".to_owned(), with_header.clone()),
                ("org-me-util".to_owned(), body.to_owned()),
            ]
        );
        let refused = linked_profiles(&answer(&format!("{body}up /bin/sh\n"))).unwrap_err();
        assert!(refused.contains("org_me_util.ovpn") && refused.contains("Nothing was imported"));
        assert!(linked_profiles("<html>expired</html>").is_err());
        assert!(linked_profiles("{}").is_err());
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
