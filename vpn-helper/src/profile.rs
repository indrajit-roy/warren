//! Checks an OpenVPN profile before the root helper accepts it. A profile can tell OpenVPN to run a
//! program or write a file, so only the settings below are accepted, and all keys must be inline.

/// The settings that Pritunl profiles use, and network settings that cannot run a program or name a file.
#[rustfmt::skip]
const ALLOWED_SETTINGS: &[&str] = &[
    "auth", "auth-nocache", "cipher", "client", "comp-lzo", "compress", "connect-retry", "connect-timeout",
    "data-ciphers", "data-ciphers-fallback", "dev", "dev-type", "explicit-exit-notify", "float",
    "hand-window", "keepalive", "key-direction", "mssfix", "mute", "nobind", "persist-key", "persist-tun",
    "ping", "ping-restart", "proto", "push-peer-info", "rcvbuf", "remote", "remote-cert-tls", "remote-random",
    "reneg-sec", "resolv-retry", "server-poll-timeout", "sndbuf", "tls-cipher", "tls-ciphersuites",
    "tls-client", "tls-version-min", "tun-mtu", "verb", "verify-x509-name",
];

/// Blocks of inline key material, written as `<ca> ... </ca>`.
const ALLOWED_BLOCKS: &[&str] = &["ca", "cert", "key", "tls-auth", "tls-crypt", "tls-crypt-v2"];

/// Gives an id that is safe in a path and a command: `Staging-Server.ovpn` gives `Staging-Server`.
pub fn profile_id(name: &str) -> Result<String, String> {
    let id = name.trim().trim_end_matches(".ovpn");
    if (1..=40).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-') {
        return Ok(id.to_owned());
    }
    Err(format!("the profile name \"{id}\" must have 1 to 40 letters, digits or hyphens"))
}

/// Example error: `line 4: the setting "up" is not allowed`.
pub fn validate(config: &str) -> Result<(), String> {
    let mut open_block: Option<&str> = None;
    let mut has_remote = false;
    for (index, line) in config.lines().enumerate() {
        let line = line.trim();
        let tag = |open: &str| line.strip_prefix(open).and_then(|rest| rest.strip_suffix('>'));
        let refuse = |problem: String| Err(format!("line {}: {problem}", index + 1));
        if let Some(block) = open_block {
            if tag("</") == Some(block) {
                open_block = None;
            }
            continue;
        }
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if let Some(block) = tag("<") {
            match ALLOWED_BLOCKS.iter().find(|allowed| **allowed == block) {
                Some(allowed) => open_block = Some(allowed),
                None => return refuse(format!("the block <{block}> is not allowed")),
            }
            continue;
        }
        let mut words = line.split_whitespace();
        let setting = words.next().unwrap_or_default();
        // Pritunl puts its ids in `setenv UV_...`. Other names can change how OpenVPN or a script behaves.
        let is_allowed = match setting {
            "setenv" => words.next().is_some_and(|name| name.starts_with("UV_")),
            _ => ALLOWED_SETTINGS.contains(&setting),
        };
        if !is_allowed {
            return refuse(format!("the setting \"{setting}\" is not allowed"));
        }
        has_remote |= setting == "remote";
    }
    match open_block {
        Some(block) => Err(format!("the block <{block}> has no end")),
        None if !has_remote => Err("the profile has no \"remote\" line, so it names no server".to_owned()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "setenv UV_ID abc\nclient\ndev tun\nremote vpn.example.com 1194 udp\n\
                        # a comment\n<ca>\n-----BEGIN CERTIFICATE-----\nup /bin/sh\n</ca>\nkey-direction 1\n";

    #[test]
    fn a_pritunl_style_profile_is_accepted() {
        assert_eq!(validate(GOOD), Ok(()));
    }

    #[test]
    fn settings_that_run_programs_or_name_files_are_refused() {
        #[rustfmt::skip]
        let bad_lines = [
            "up /tmp/evil.sh", "script-security 3", "plugin /tmp/evil.so", "route-up \"/bin/sh -c id\"",
            "config /etc/other.conf", "log /etc/passwd", "ca /Users/me/ca.crt", "setenv PATH /tmp",
            "management 127.0.0.1 7505", "redirect-gateway def1", "<connection>",
        ];
        for bad in bad_lines {
            assert!(validate(&format!("{GOOD}{bad}\n")).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn a_profile_must_name_a_server_and_close_its_blocks() {
        assert!(validate("client\ndev tun\n").is_err());
        assert!(validate("remote a.example.com 1194\n<key>\nabc\n").is_err());
    }

    #[test]
    fn profile_ids_are_safe_names() {
        assert_eq!(profile_id("Staging-Server.ovpn").unwrap(), "Staging-Server");
        for bad in ["", "../etc", "a b", "a/b", "x;rm", &"a".repeat(41)] {
            assert!(profile_id(bad).is_err(), "{bad:?} must be refused");
        }
    }
}
