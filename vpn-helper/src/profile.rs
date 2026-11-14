//! Checks an OpenVPN profile before the helper, which runs as root, accepts it.
//!
//! A profile can tell OpenVPN to run a program or to write a file. So the helper accepts only the
//! settings in the list below, and all key material must be inside the profile.

/// Settings that a profile may contain. These are the settings that Pritunl profiles use, and
/// common network settings that cannot run a program or name a file.
const ALLOWED_SETTINGS: &[&str] = &[
    "auth",
    "auth-nocache",
    "cipher",
    "client",
    "comp-lzo",
    "compress",
    "connect-retry",
    "connect-timeout",
    "data-ciphers",
    "data-ciphers-fallback",
    "dev",
    "dev-type",
    "explicit-exit-notify",
    "float",
    "hand-window",
    "keepalive",
    "key-direction",
    "mssfix",
    "mute",
    "nobind",
    "persist-key",
    "persist-tun",
    "ping",
    "ping-restart",
    "proto",
    "push-peer-info",
    "rcvbuf",
    "remote",
    "remote-cert-tls",
    "remote-random",
    "reneg-sec",
    "resolv-retry",
    "server-poll-timeout",
    "sndbuf",
    "tls-cipher",
    "tls-ciphersuites",
    "tls-client",
    "tls-version-min",
    "tun-mtu",
    "verb",
    "verify-x509-name",
];

/// Blocks of key material that a profile may contain, written as `<ca> ... </ca>`.
const ALLOWED_BLOCKS: &[&str] = &["ca", "cert", "key", "tls-auth", "tls-crypt", "tls-crypt-v2"];

/// Gives the id of a profile from the name of its file.
/// Example: `profile_id("Staging-Server.ovpn")` gives `Ok("Staging-Server")`.
///
/// The id has only letters, digits and hyphens, so it is safe in a file path and in a command.
pub fn profile_id(name: &str) -> Result<String, String> {
    let id = name.trim().trim_end_matches(".ovpn");
    let is_valid = (1..=40).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    if is_valid {
        Ok(id.to_owned())
    } else {
        Err(format!(
            "the profile name \"{id}\" must have 1 to 40 letters, digits or hyphens"
        ))
    }
}

/// Checks that each line of a profile is an allowed setting or is inside an allowed block.
/// The error names the line, for example `line 4: the setting "up" is not allowed`.
pub fn validate(config: &str) -> Result<(), String> {
    let mut open_block: Option<&str> = None;
    let mut has_remote = false;
    for (index, line) in config.lines().enumerate() {
        let line = line.trim();
        let refuse = |problem: String| Err(format!("line {}: {problem}", index + 1));

        if let Some(block) = open_block {
            if line
                .strip_prefix("</")
                .and_then(|rest| rest.strip_suffix('>'))
                == Some(block)
            {
                open_block = None;
            }
            continue;
        }
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(block) = line
            .strip_prefix('<')
            .and_then(|rest| rest.strip_suffix('>'))
        {
            match ALLOWED_BLOCKS.iter().find(|allowed| **allowed == block) {
                Some(allowed) => open_block = Some(allowed),
                None => return refuse(format!("the block <{block}> is not allowed")),
            }
            continue;
        }

        let mut words = line.split_whitespace();
        let setting = words.next().unwrap_or_default();
        // Pritunl puts the user and server ids in `setenv UV_...`. Other names can change how
        // OpenVPN or a script behaves, so only that prefix is accepted.
        let is_allowed = if setting == "setenv" {
            words.next().is_some_and(|name| name.starts_with("UV_"))
        } else {
            ALLOWED_SETTINGS.contains(&setting)
        };
        if !is_allowed {
            return refuse(format!("the setting \"{setting}\" is not allowed"));
        }
        has_remote |= setting == "remote";
    }
    if let Some(block) = open_block {
        return Err(format!("the block <{block}> has no end"));
    }
    if !has_remote {
        return Err("the profile has no \"remote\" line, so it names no server".to_owned());
    }
    Ok(())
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
        for bad in [
            "up /tmp/evil.sh",
            "script-security 3",
            "plugin /tmp/evil.so",
            "route-up \"/bin/sh -c id\"",
            "config /etc/other.conf",
            "log /etc/passwd",
            "ca /Users/me/ca.crt",
            "setenv PATH /tmp",
            "management 127.0.0.1 7505",
            "redirect-gateway def1",
            "<connection>",
        ] {
            let config = format!("{GOOD}{bad}\n");
            assert!(validate(&config).is_err(), "{bad:?} must be refused");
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
