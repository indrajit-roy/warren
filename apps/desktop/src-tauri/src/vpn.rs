//! The tray process side of the VPN. It owns the company domain lists, the user's changes to them,
//! and the link to the root helper that runs the tunnels. The tray menu and the window read it.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, Write};
use std::sync::{Mutex, MutexGuard, OnceLock, atomic::AtomicBool, atomic::AtomicU64, atomic::Ordering::Relaxed};
use std::time::{Duration, Instant};
use std::{net::Shutdown, os::unix::net::UnixStream, process::Command as Process, process::Stdio};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use vpn_helper::net::parse_domain;
use vpn_helper::profile::{profile_id, validate};
use vpn_helper::protocol::{Event, ProfileState, Request, SOCKET_PATH, Status, json_line};

use crate::{protocol::Message, tray};
#[cfg(target_os = "macos")]
use std::{fs, path::Path};

const OVERRIDES_FILE: &str = "vpn-overrides.json";
// macOS installs the helper at the first import. The Linux package enables the socket (Silverblue:
// after a restart).
#[cfg(target_os = "macos")]
const HELPER_MISSING: &str = "The VPN is not set up. Import a profile in the window to set it up.";
#[cfg(target_os = "linux")]
const HELPER_MISSING: &str = "The VPN helper does not run. Restart the computer, or run: \
    sudo systemctl enable --now warren-vpnd.socket";

#[derive(Default)]
pub struct Vpn {
    /// Open only while a tunnel runs or the window is open, so the helper can stop when not needed.
    link: Mutex<Option<UnixStream>>,
    /// Counts the links, so the reader of an old link does not close a newer one.
    link_number: AtomicU64,
    /// One lock, so a reader never sees the profiles of one moment with the error of another.
    data: Mutex<VpnData>,
    /// True while the helper install or a link download runs, so a second click does not start another.
    #[cfg(target_os = "macos")]
    installing: AtomicBool,
    importing: AtomicBool,
}

#[derive(Default)]
struct VpnData {
    profiles: Vec<ProfileState>,
    error: Option<String>,
    overrides: HashMap<String, ProfileOverrides>,
    /// Requests with no answer yet. The link must stay open until they have one.
    unanswered: u64,
}

/// The user's changes to the company domain list of one profile. `disabled` can have both kinds.
#[rustfmt::skip]
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct ProfileOverrides { added: Vec<String>, disabled: Vec<String> }

#[rustfmt::skip]
#[derive(Serialize, Debug)]
#[serde(rename_all = "lowercase")]
enum Source { Company, User }

#[rustfmt::skip]
#[derive(Serialize)]
struct DomainEntry { domain: String, source: Source, enabled: bool }

/// A command from the window. Example: `{"cmd":"import_link","link":"pritunl://vpn.example.com/ku/AbCd"}`.
#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Command {
    Connect { profile: String },
    Disconnect { profile: String },
    Import { name: String, config: String },
    ImportLink { link: String },
    Remove { profile: String },
    SetOverrides { profile: String, added: Vec<String>, disabled: Vec<String> },
}

// shortcut: reads a mock file built into the app; in production, call the control plane server.
fn fetch_company_domains() -> HashMap<String, Vec<String>> {
    #[rustfmt::skip]
    #[derive(Deserialize)]
    struct Mock { profiles: HashMap<String, MockProfile> }
    #[rustfmt::skip]
    #[derive(Deserialize)]
    struct MockProfile { #[serde(default)] domains: Vec<String> }
    let mock: Mock = serde_json::from_str(include_str!("../mock/vpn-domains.json")).expect("the mock is valid");
    mock.profiles.into_iter().map(|(id, profile)| (id, profile.domains)).collect()
}

fn company_domains(profile: &str) -> &'static [String] {
    static DOMAINS: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    DOMAINS.get_or_init(fetch_company_domains).get(profile).map_or(&[], Vec::as_slice)
}

/// Gives the company list with the user's changes on top. A new company list keeps the changes.
fn domain_entries(company: &[String], overrides: &ProfileOverrides) -> Vec<DomainEntry> {
    let entry = |domain: &String, source| DomainEntry {
        domain: domain.clone(),
        source,
        enabled: !overrides.disabled.contains(domain),
    };
    let user_domains = overrides.added.iter().filter(|domain| !company.contains(domain));
    let company_entries = company.iter().map(|domain| entry(domain, Source::Company));
    company_entries.chain(user_domains.map(|domain| entry(domain, Source::User))).collect()
}

impl VpnData {
    fn entries(&self, profile: &str) -> Vec<DomainEntry> {
        domain_entries(company_domains(profile), self.overrides.get(profile).unwrap_or(&ProfileOverrides::default()))
    }

    fn domains_in_use(&self, profile: &str) -> Vec<String> {
        self.entries(profile).into_iter().filter(|entry| entry.enabled).map(|entry| entry.domain).collect()
    }

    /// The ids of the profiles whose tunnel starts or runs.
    fn active(&self) -> impl Iterator<Item = &str> {
        self.profiles.iter().filter(|profile| profile.status.is_active()).map(|profile| profile.id.as_str())
    }
}

impl Vpn {
    /// Gives `true` when a link was open.
    fn close_link(&self) -> bool {
        let link = self.link.lock().unwrap().take();
        link.map(|link| link.shutdown(Shutdown::Both)).is_some()
    }
}

/// Drop the guard before a call that locks the data again, such as `publish`.
fn lock_data(app: &AppHandle) -> MutexGuard<'_, VpnData> {
    app.state::<Vpn>().inner().data.lock().unwrap()
}

pub fn load(app: &AppHandle) -> Vpn {
    let saved = crate::read_config(app, OVERRIDES_FILE).and_then(|text| serde_json::from_str(&text).ok());
    Vpn { data: Mutex::new(VpnData { overrides: saved.unwrap_or_default(), ..VpnData::default() }), ..Vpn::default() }
}

pub fn view_json(app: &AppHandle) -> String {
    let importing = app.state::<Vpn>().importing.load(Relaxed);
    let data = lock_data(app);
    let view = |ProfileState { id, status, dns_servers, skipped_routes, .. }: &ProfileState| {
        json!({ "id": id, "status": status, "dnsServers": dns_servers, "skippedRoutes": skipped_routes,
            "domains": data.entries(id) })
    };
    let profiles: Vec<Value> = data.profiles.iter().map(view).collect();
    json!({ "error": data.error, "importing": importing, "profiles": profiles }).to_string()
}

pub fn menu_entries(app: &AppHandle) -> (Option<String>, Vec<(String, Status)>) {
    let data = lock_data(app);
    let profiles = data.profiles.iter().map(|profile| (profile.id.clone(), profile.status.clone()));
    (data.error.clone(), profiles.collect())
}

/// Shows the current VPN state in the tray menu and in the window.
fn publish(app: &AppHandle) {
    tray::tell_window(app, Message::Vpn(view_json(app)));
    crate::on_main_thread(app, tray::refresh_menu);
}

fn show_error(app: &AppHandle, message: String) {
    lock_data(app).error = Some(message);
    publish(app);
}

/// Closes the link when no tunnel runs, the window is closed and each request has its answer. The
/// helper stops by itself some seconds later.
pub fn close_link_if_idle(app: &AppHandle) {
    let busy = {
        let data = lock_data(app);
        data.active().next().is_some() || data.unanswered > 0
    };
    if !busy && !tray::window_is_open(app) {
        app.state::<Vpn>().close_link();
    }
}

fn read_events(app: AppHandle, link: UnixStream, link_number: u64) {
    let vpn = app.state::<Vpn>();
    for line in BufReader::new(link).lines().map_while(Result::ok) {
        let mut data = lock_data(&app);
        match serde_json::from_str(&line) {
            Ok(Event::State { profiles }) => (data.profiles, data.error) = (profiles, None),
            Ok(Event::Error { message }) => data.error = Some(message),
            Ok(Event::Ok) | Err(_) => continue,
        }
        // The helper sends one event for each request, and more when a tunnel changes by itself.
        data.unanswered = data.unanswered.saturating_sub(1);
        drop(data);
        publish(&app);
        close_link_if_idle(&app);
    }
    if vpn.link_number.load(Relaxed) == link_number {
        let helper_went_away = vpn.close_link();
        lock_data(&app).unanswered = 0;
        // A new helper removes the tunnels of the old one, so ask it for the true state.
        if helper_went_away {
            refresh(&app);
        }
    }
}

/// Opens the link first if it is closed.
fn send(app: &AppHandle, request: &Request) {
    let vpn = app.state::<Vpn>();
    let mut link = vpn.link.lock().unwrap();
    if link.is_none() {
        let opened = UnixStream::connect(SOCKET_PATH).and_then(|stream| Ok((stream.try_clone()?, stream)));
        let Ok((for_reading, stream)) = opened else {
            drop(link);
            return show_error(app, HELPER_MISSING.to_owned());
        };
        let (handle, link_number) = (app.clone(), vpn.link_number.fetch_add(1, Relaxed) + 1);
        std::thread::spawn(move || read_events(handle, for_reading, link_number));
        *link = Some(stream);
    }
    lock_data(app).unanswered += 1;
    if !link.as_mut().is_some_and(|stream| stream.write_all(json_line(request).as_bytes()).is_ok()) {
        link.take();
        drop(link);
        show_error(app, "The link to the VPN helper broke. Try again.".to_owned());
    }
}

/// macOS: AppleScript that shows the admin password dialog and runs its first argument with bash.
#[cfg(target_os = "macos")]
const RUN_AS_ADMIN: &str = r#"do shell script "/bin/bash " & quoted form of item 1 of arguments with prompt "Warren needs to install its VPN helper." with administrator privileges"#;

/// True when both files exist and have the same content. It checks the length first, as they are big.
#[cfg(target_os = "macos")]
fn same_content(first: &Path, second: &Path) -> bool {
    let length = |path| fs::metadata(path).map(|metadata| metadata.len()).ok();
    length(first).is_some_and(|size| length(second) == Some(size))
        && matches!((fs::read(first), fs::read(second)), (Ok(a), Ok(b)) if a == b)
}

#[cfg(target_os = "macos")]
fn install_helper(parts: &Path) -> Result<(), String> {
    // shortcut: root runs a script from the app bundle, which the user can change; replace with the
    // system's helper registration when the app has an Apple developer signature.
    let output = Process::new("/usr/bin/osascript")
        .args(["-e", "on run arguments", "-e", RUN_AS_ADMIN, "-e", "end run"])
        .arg(parts.join("install_vpn_helper.sh"))
        .output()
        .map_err(|error| format!("Could not start the install of the VPN helper: {error}"))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let reason = stderr.lines().last().unwrap_or("no reason given").trim();
    if output.status.success() { Ok(()) } else { Err(format!("The VPN helper was not installed: {reason}")) }
}

/// Runs `action` once the helper runs. macOS: the app first installs its helper and OpenVPN when they are
/// missing or old. The install waits for the user, so it runs off the main thread.
#[cfg(target_os = "macos")]
fn with_helper(app: &AppHandle, action: impl FnOnce(&AppHandle) + Send + 'static) {
    let is_current = |parts: &Path| {
        let same = |name: &str, installed: &str| same_content(&parts.join(name), Path::new(installed));
        Path::new(SOCKET_PATH).exists()
            && same("warren-vpnd", "/Library/PrivilegedHelperTools/dev.warren.vpnd")
            && same("openvpn", "/Library/Application Support/Warren/bin/openvpn")
    };
    // The bundle folder with the helper, OpenVPN and the install script. A developer run has none.
    let parts = app.path().resource_dir().map(|dir| dir.join("vpn")).ok();
    let Some(parts) = parts.filter(|parts| parts.join("install_vpn_helper.sh").is_file() && !is_current(parts)) else {
        return action(app);
    };
    if app.state::<Vpn>().installing.swap(true, Relaxed) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let installed = install_helper(&parts);
        let vpn = app.state::<Vpn>();
        vpn.installing.store(false, Relaxed);
        match installed {
            Ok(()) => {
                vpn.close_link(); // The old helper is gone, and a link to it is dead.
                lock_data(&app).error = None;
                action(&app);
            }
            Err(problem) => show_error(&app, problem),
        }
    });
}

/// On Linux the package installs the helper (packaging/linux), so the app installs nothing.
#[cfg(target_os = "linux")]
fn with_helper(app: &AppHandle, action: impl FnOnce(&AppHandle) + Send + 'static) {
    action(app);
}

/// The answer arrives as an event.
pub fn refresh(app: &AppHandle) {
    send(app, &Request::Status);
}

fn connect(app: &AppHandle, profile: String) {
    with_helper(app, move |app| {
        let domains = lock_data(app).domains_in_use(&profile);
        send(app, &Request::Connect { profile, domains });
    });
}

pub fn toggle(app: &AppHandle, profile: String) {
    if lock_data(app).active().any(|id| id == profile) {
        send(app, &Request::Disconnect { profile });
    } else {
        connect(app, profile);
    }
}

fn set_overrides(app: &AppHandle, profile: String, added: Vec<String>, disabled: Vec<String>) {
    let checked = |domains: Vec<String>| domains.iter().map(|domain| parse_domain(domain)).collect();
    let (added, disabled): (Vec<String>, Vec<String>) = match (checked(added), checked(disabled)) {
        (Ok(added), Ok(disabled)) => (added, disabled),
        (Err(problem), _) | (_, Err(problem)) => return show_error(app, problem),
    };
    let mut data = lock_data(app);
    if added.is_empty() && disabled.is_empty() {
        data.overrides.remove(&profile);
    } else {
        data.overrides.insert(profile.clone(), ProfileOverrides { added, disabled });
    }
    let saved = serde_json::to_string_pretty(&data.overrides).expect("overrides have only strings and lists");
    if let Err(error) = crate::write_config(app, OVERRIDES_FILE, &saved) {
        drop(data);
        return show_error(app, format!("Could not save the domain list: {error}"));
    }
    data.error = None;
    let domains = data.domains_in_use(&profile);
    drop(data);
    publish(app);
    send(app, &Request::SetDomains { profile, domains });
}

fn remove(app: &AppHandle, profile: String) {
    if lock_data(app).active().any(|id| id == profile) {
        return show_error(app, format!("Disconnect {profile} before you remove it."));
    }
    set_overrides(app, profile.clone(), Vec::new(), Vec::new());
    send(app, &Request::Remove { profile });
}

/// Changes a Pritunl profile link into the address that gives the profiles as JSON.
/// Example: `pritunl://vpn.example.com/ku/AbCd` gives `https://vpn.example.com/ku/AbCd`.
fn profile_link_address(link: &str) -> Result<String, String> {
    let link = link.trim();
    let rest = link.strip_prefix("pritunl://").or_else(|| link.strip_prefix("https://"));
    let rest = rest.ok_or("The link must start with pritunl:// or https://")?;
    // The address goes into one line of curl settings, so it must not end the quotes of that line.
    let is_safe = |byte: u8| byte.is_ascii_graphic() && byte != b'"' && byte != b'\\';
    if rest.is_empty() || !rest.bytes().all(is_safe) {
        return Err("The link has a character that a link cannot have.".to_owned());
    }
    // A `/k/` link opens a page for a person. The same key with `/ku/` gives the profiles as JSON.
    Ok(format!("https://{}", rest.replacen("/k/", "/ku/", 1)))
}

/// Reads a Pritunl link's answer (file name to profile text) and checks each profile as a file import does. A
/// profile's name is the server name in its header, or else its file name, e.g. `Staging Server` → `Staging-Server`.
fn linked_profiles(answer: &str) -> Result<Vec<(String, String)>, String> {
    let files: BTreeMap<String, String> = serde_json::from_str(answer)
        .map_err(|_| "The link did not give VPN profiles. Get a new link and try again.")?;
    if files.is_empty() {
        return Err("The link gave no VPN profiles.".to_owned());
    }
    let safe = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
    let (mut profiles, mut problems) = (Vec::new(), Vec::new());
    for (file_name, config) in files {
        // Pritunl starts a profile with its details as JSON, with `#` before each line.
        let header: String = config.lines().map_while(|line| line.strip_prefix('#')).collect();
        let header: Value = serde_json::from_str(&header).unwrap_or_default();
        let name = header["server"].as_str().unwrap_or(file_name.trim_end_matches(".ovpn"));
        let name: String = name.trim().chars().take(40).map(safe).collect();
        match profile_id(&name).and_then(|_| validate(&config)) {
            Ok(()) => profiles.push((name, config)),
            Err(problem) => problems.push(format!("{file_name}: {problem}")),
        }
    }
    // One bad profile stops the import, so the user sees one clear result.
    if problems.is_empty() { Ok(profiles) } else { Err(format!("Nothing was imported. {}", problems.join("; "))) }
}

/// Downloads the answer of a Pritunl link with the system's `curl`, which checks the server's
/// certificate against the system's list.
fn download_link(address: &str) -> Result<String, String> {
    let failed = |reason: &str| format!("Could not get the profiles from the link: {reason}");
    #[rustfmt::skip]
    let mut curl = Process::new("/usr/bin/curl")
        .args(["--silent", "--show-error", "--fail", "--proto", "=https", "--max-time", "30", "--max-filesize", "1000000",
            "--user-agent", "pritunl", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| failed(&error.to_string()))?;
    // The link is a secret, and other users can see the arguments of a process, so curl reads it.
    if let Some(mut input) = curl.stdin.take() {
        let _ = writeln!(input, "url = \"{address}\"");
    }
    let output = curl.wait_with_output().map_err(|error| failed(&error.to_string()))?;
    if !output.status.success() {
        // The first line has the reason. For a certificate problem, curl adds lines of advice.
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(failed(reason.lines().next().unwrap_or("no reason given").trim_start_matches("curl: ")));
    }
    String::from_utf8(output.stdout).map_err(|_| failed("the answer is not text"))
}

fn import_link(app: &AppHandle, link: &str) {
    let address = match profile_link_address(link) {
        Ok(address) => address,
        Err(problem) => return show_error(app, problem),
    };
    if app.state::<Vpn>().importing.swap(true, Relaxed) {
        return;
    }
    lock_data(app).error = None;
    publish(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let profiles = download_link(&address).and_then(|answer| linked_profiles(&answer));
        app.state::<Vpn>().importing.store(false, Relaxed);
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

pub fn handle_command(app: &AppHandle, json: &str) {
    match serde_json::from_str(json) {
        Ok(Command::Connect { profile }) => connect(app, profile),
        Ok(Command::Disconnect { profile }) => send(app, &Request::Disconnect { profile }),
        Ok(Command::Import { name, config }) => {
            with_helper(app, move |app| send(app, &Request::Import { name, config }))
        }
        Ok(Command::ImportLink { link }) => import_link(app, &link),
        Ok(Command::Remove { profile }) => remove(app, profile),
        Ok(Command::SetOverrides { profile, added, disabled }) => set_overrides(app, profile, added, disabled),
        Err(error) => show_error(app, format!("The VPN command is not valid: {error}")),
    }
}

pub fn disconnect_all(app: &AppHandle) {
    let active: Vec<String> = lock_data(app).active().map(str::to_owned).collect();
    for profile in active {
        send(app, &Request::Disconnect { profile });
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    while lock_data(app).active().next().is_some() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gives each entry as "domain Source enabled". Example: "mine.dev User true".
    fn entries(company: &[&str], added: &[&str], disabled: &[&str]) -> Vec<String> {
        let owned = |domains: &[&str]| domains.iter().map(|domain| domain.to_string()).collect::<Vec<_>>();
        let overrides = ProfileOverrides { added: owned(added), disabled: owned(disabled) };
        let entries = domain_entries(&owned(company), &overrides);
        entries.iter().map(|entry| format!("{} {:?} {}", entry.domain, entry.source, entry.enabled)).collect()
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn same_content_is_true_only_for_equal_files() {
        let dir = std::env::temp_dir().join(format!("warren-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let file = |name: &str, content: &[u8]| {
            fs::write(dir.join(name), content).unwrap();
            dir.join(name)
        };
        let (big, mut changed) = (vec![7; 200_000], vec![7; 200_000]);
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
        let list =
            entries(&["a.corp.com", "b.corp.com"], &["mine.dev", "a.corp.com"], &["b.corp.com", "gone.corp.com"]);
        assert_eq!(list, ["a.corp.com Company true", "b.corp.com Company false", "mine.dev User true"]);
    }

    #[test]
    fn the_user_can_turn_off_a_domain_that_the_user_added() {
        let list = entries(&[], &["mine.dev", "other.dev"], &["mine.dev"]);
        assert_eq!(list, ["mine.dev User false", "other.dev User true"]);
    }

    #[test]
    fn a_new_company_list_keeps_the_user_changes() {
        let list = entries(&["b.corp.com", "c.corp.com"], &["mine.dev"], &["b.corp.com"]);
        assert_eq!(list, ["b.corp.com Company false", "c.corp.com Company true", "mine.dev User true"]);
    }

    #[test]
    fn a_pritunl_link_becomes_the_https_address_of_its_json() {
        let address = "https://vpn.example.com/ku/AbCd";
        assert_eq!(profile_link_address(" pritunl://vpn.example.com/ku/AbCd\n").unwrap(), address);
        assert_eq!(profile_link_address("https://vpn.example.com/k/AbCd").unwrap(), address);
        let bad =
            ["", "http://vpn.example.com/ku/x", "pritunl://", "https://a/ku/x\" -o \"/tmp/f", "file:///etc/passwd"];
        for bad in bad {
            assert!(profile_link_address(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn the_profiles_of_a_link_get_the_server_name_and_the_profile_check() {
        let body = "client\ndev tun\nremote vpn.example.com 1194 udp\n";
        let with_header = format!("#{{\n#\t\"user\": \"me\",\n#\t\"server\": \"Staging Server\"\n#}}\n{body}");
        let answer = |second: &str| json!({"org_me_staging.ovpn": with_header, "org_me_util.ovpn": second}).to_string();
        assert_eq!(
            linked_profiles(&answer(body)).unwrap(),
            [("Staging-Server".to_owned(), with_header.clone()), ("org-me-util".to_owned(), body.to_owned())]
        );
        let refused = linked_profiles(&answer(&format!("{body}up /bin/sh\n"))).unwrap_err();
        assert!(refused.contains("org_me_util.ovpn") && refused.contains("Nothing was imported"));
        assert!(linked_profiles("<html>expired</html>").is_err());
        assert!(linked_profiles("{}").is_err());
    }

    #[test]
    fn the_mock_company_list_is_valid() {
        let company = fetch_company_domains();
        assert!(company.values().flatten().all(|domain| parse_domain(domain).as_deref() == Ok(domain)));
    }
}
