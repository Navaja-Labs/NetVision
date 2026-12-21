//! Conservative, evidence-based device identification.
//!
//! Vendor prefixes are hints only. They cannot identify an exact device model or owner.
use netvision_core::IdentificationHint;

/// Returns a low-confidence vendor hint for a syntactically valid MAC address.
///
/// This small built-in prefix list is illustrative, not a complete IEEE registry.
/// Randomized MAC addresses may not identify the hardware manufacturer.
pub fn vendor_from_mac(mac: &str) -> Option<IdentificationHint> {
    let normalized = normalize_mac(mac)?;
    let prefix = &normalized[..6];
    let vendor = match prefix {
        "001B63" => "Apple (known OUI prefix)",
        "001A2B" => "Cisco (known OUI prefix)",
        "8C7712" => "Samsung (known OUI prefix)",
        "001D0D" => "Sony (known OUI prefix)",
        "7C1E52" => "Microsoft (known OUI prefix)",
        "001B21" => "Intel (known OUI prefix)",
        _ => return None,
    };
    IdentificationHint::new(vendor, 35, vec![
        format!("MAC OUI prefix: {prefix}"),
        "Small built-in reference list; verify against a current IEEE registry".to_owned(),
    ])
}

/// Creates a low-confidence hint from vendor metadata supplied by another source.
pub fn vendor_hint(vendor: &str) -> Option<IdentificationHint> {
    let vendor = vendor.trim();
    if vendor.is_empty() { return None; }
    IdentificationHint::new(vendor, 35,
        vec!["Vendor metadata supplied by an external/local source".to_owned()])
}

fn normalize_mac(value: &str) -> Option<String> {
    let hex: String = value.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() != 12 || value.chars().any(|c|
        !c.is_ascii_hexdigit() && !matches!(c, ':' | '-' | '.')) {
        return None;
    }
    Some(hex.to_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_prefix_as_low_confidence_hint() {
        let hint = vendor_from_mac("00:1b:63:aa:bb:cc").unwrap();
        assert_eq!(hint.confidence, 35);
        assert!(hint.label.starts_with("Apple"));
    }

    #[test]
    fn accepts_common_mac_notations() {
        assert!(vendor_from_mac("001A.2B00.0001").is_some());
        assert!(vendor_from_mac("00-1A-2B-00-00-01").is_some());
    }

    #[test]
    fn rejects_invalid_and_unknown_addresses() {
        assert!(vendor_from_mac("not-a-mac").is_none());
        assert!(vendor_from_mac("02:00:00:00:00:01").is_none());
        assert!(vendor_hint("  ").is_none());
    }
}
