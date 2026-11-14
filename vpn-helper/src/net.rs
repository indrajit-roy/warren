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
}
