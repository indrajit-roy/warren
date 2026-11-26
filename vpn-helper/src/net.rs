//! Rules for domain names and network ranges.

use std::net::Ipv4Addr;

use crate::protocol::Route;

/// The address range that Tailscale uses for its machines (100.64.0.0/10).
pub const TAILSCALE_RANGE: Route = Route {
    network: Ipv4Addr::new(100, 64, 0, 0),
    netmask: Ipv4Addr::new(255, 192, 0, 0),
};

/// Checks a domain name and gives its normal form.
/// Example: `parse_domain("*.Util.Smallcase.com")` gives `Ok("util.smallcase.com")`.
///
/// The result has only letters, digits, hyphens and dots, so it is safe in a `scutil` command.
pub fn parse_domain(text: &str) -> Result<String, String> {
    let lower = text.trim().to_ascii_lowercase();
    let domain = lower
        .strip_prefix("*.")
        .unwrap_or(&lower)
        .trim_end_matches('.');
    let labels: Vec<&str> = domain.split('.').collect();
    let label_is_valid = |label: &&str| {
        (1..=63).contains(&label.len())
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            && !label.starts_with('-')
            && !label.ends_with('-')
    };
    if domain.len() > 253 || labels.len() < 2 || !labels.iter().all(label_is_valid) {
        return Err(format!(
            "\"{}\" is not a domain name such as corp.example.com",
            text.trim()
        ));
    }
    Ok(domain.to_owned())
}

/// True when the two ranges share at least one address.
pub fn overlaps(first: Route, second: Route) -> bool {
    let shared_mask = u32::from(first.netmask) & u32::from(second.netmask);
    u32::from(first.network) & shared_mask == u32::from(second.network) & shared_mask
}

/// Gives the number of leading one bits of a netmask, or `None` when the ones are not all at the
/// start. Example: `prefix_length(255.255.240.0)` gives `Some(20)`.
pub fn prefix_length(netmask: Ipv4Addr) -> Option<u32> {
    let bits = u32::from(netmask);
    let ones = bits.leading_ones();
    (bits.checked_shl(ones).unwrap_or(0) == 0).then_some(ones)
}

/// Checks the name of a tunnel interface that OpenVPN gives, for example `tun0` or `utun5`.
/// The name goes to `ip` and `resolvectl` as an argument, so it must be a plain interface name.
pub fn parse_device(text: &str) -> Result<String, String> {
    let is_valid = (1..=15).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        && !text.starts_with(['-', '.']);
    if is_valid {
        Ok(text.to_owned())
    } else {
        Err(format!("\"{text}\" is not an interface name"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(network: [u8; 4], netmask: [u8; 4]) -> Route {
        Route {
            network: network.into(),
            netmask: netmask.into(),
        }
    }

    #[test]
    fn domains_get_a_normal_form() {
        assert_eq!(
            parse_domain(" *.Util.Smallcase.com. ").unwrap(),
            "util.smallcase.com"
        );
        assert_eq!(
            parse_domain("stag.smallcase.com").unwrap(),
            "stag.smallcase.com"
        );
    }

    #[test]
    fn bad_domains_are_refused() {
        for bad in [
            "",
            "com",
            "a..b",
            "-a.com",
            "a b.com",
            "x.com\nd.add Evil",
            "é.com",
            "a.com/x",
        ] {
            assert!(parse_domain(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn ranges_overlap_when_one_is_inside_the_other() {
        let company = route([10, 12, 0, 0], [255, 255, 0, 0]);
        assert!(overlaps(company, route([10, 12, 6, 0], [255, 255, 255, 0])));
        assert!(overlaps(company, route([10, 0, 0, 0], [255, 0, 0, 0])));
        assert!(!overlaps(company, route([10, 13, 0, 0], [255, 255, 0, 0])));
        assert!(overlaps(
            TAILSCALE_RANGE,
            route([100, 100, 100, 100], [255, 255, 255, 255])
        ));
        assert!(!overlaps(
            TAILSCALE_RANGE,
            route([100, 128, 0, 0], [255, 192, 0, 0])
        ));
    }

    #[test]
    fn netmasks_give_their_prefix_length() {
        assert_eq!(prefix_length([255, 255, 240, 0].into()), Some(20));
        assert_eq!(prefix_length([255, 255, 255, 255].into()), Some(32));
        assert_eq!(prefix_length([0, 0, 0, 0].into()), Some(0));
        assert_eq!(prefix_length([255, 0, 255, 0].into()), None);
    }

    #[test]
    fn only_plain_interface_names_pass() {
        assert_eq!(parse_device("tun0"), Ok("tun0".to_owned()));
        assert_eq!(parse_device("utun12"), Ok("utun12".to_owned()));
        assert!(parse_device("").is_err());
        assert!(parse_device("-tun0").is_err());
        assert!(parse_device("tun0 via 1.2.3.4").is_err());
        assert!(parse_device("a-name-that-is-too-long").is_err());
    }
}
