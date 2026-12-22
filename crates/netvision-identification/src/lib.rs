//! Conservative, evidence-based device identification.
//!
//! Vendor prefixes are hints only. They cannot identify an exact device model or owner.
use netvision_core::IdentificationHint;

/// Address class derived from the two standard MAC address flag bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacAddressKind {
    /// Globally administered unicast address; its OUI may identify an assignee.
    GloballyAdministered,
    /// Locally administered address, commonly used by privacy randomization.
    LocallyAdministered,
    /// Multicast/group address, not an individual adapter identifier.
    Multicast,
}

/// Classifies a syntactically valid MAC address without guessing device identity.
#[must_use]
pub fn mac_address_kind(mac: &str) -> Option<MacAddressKind> {
    let normalized = normalize_mac(mac)?;
    let first_octet = u8::from_str_radix(&normalized[..2], 16).ok()?;
    Some(if first_octet & 0b0000_0001 != 0 {
        MacAddressKind::Multicast
    } else if first_octet & 0b0000_0010 != 0 {
        MacAddressKind::LocallyAdministered
    } else {
        MacAddressKind::GloballyAdministered
    })
}

/// Returns a low-confidence vendor hint for a syntactically valid, globally administered MAC.
///
/// This small built-in prefix list is illustrative, not a complete IEEE registry.
/// Locally administered (including many randomized) and multicast MAC addresses are
/// deliberately excluded because their prefixes are not reliable hardware identifiers.
#[must_use]
pub fn vendor_from_mac(mac: &str) -> Option<IdentificationHint> {
    let normalized = normalize_mac(mac)?;
    if mac_address_kind(mac)? != MacAddressKind::GloballyAdministered {
        return None;
    }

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

    IdentificationHint::new(
        vendor,
        35,
        vec![
            format!("MAC OUI prefix: {prefix}"),
            "Globally administered unicast MAC address".to_owned(),
            "Small built-in reference list; verify against a current IEEE registry".to_owned(),
        ],
    )
}


/// A broad, explicitly heuristic device category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceCategory {
    /// General-purpose computer or workstation.
    Computer,
    /// Phone or tablet.
    Mobile,
    /// Network infrastructure such as a router or access point.
    NetworkInfrastructure,
    /// Printer or multifunction device.
    Printer,
    /// Game console.
    Console,
    /// Smart television or media streaming device.
    MediaDevice,
    /// Category cannot be inferred reliably.
    Unknown,
}

/// A category guess and the evidence used to produce it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCategoryHint {
    /// Broad category; never an exact device model.
    pub category: DeviceCategory,
    /// Confidence from 0 to 100.
    pub confidence: u8,
    /// Locally reported evidence supporting the hint.
    pub evidence: Vec<String>,
}

/// Evidence-backed category hint derived only from a locally reported hostname.
///
/// Hostname patterns are weak clues and can be customized by network owners.
/// The function intentionally returns no category for generic or ambiguous names.
#[must_use]
pub fn category_from_hostname(hostname: &str) -> Option<DeviceCategoryHint> {
    let normalized = hostname.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }

    let (category, label, confidence) = if contains_any(&normalized, &["iphone", "ipad", "android", "pixel", "galaxy"]) {
        (DeviceCategory::Mobile, "Probable mobile device", 55)
    } else if contains_any(&normalized, &["printer", "print", "laserjet", "deskjet", "epson", "brother"]) {
        (DeviceCategory::Printer, "Probable printer", 60)
    } else if contains_any(&normalized, &["xbox", "playstation", "ps4", "ps5", "nintendo", "switch"]) {
        (DeviceCategory::Console, "Probable game console", 60)
    } else if contains_any(&normalized, &["router", "gateway", "access-point", "accesspoint", "unifi", "fritz", "mikrotik"]) {
        (DeviceCategory::NetworkInfrastructure, "Probable network infrastructure", 55)
    } else if contains_any(&normalized, &["roku", "chromecast", "appletv", "firetv", "smart-tv", "samsung-tv", "lg-tv"]) {
        (DeviceCategory::MediaDevice, "Probable media device", 55)
    } else if contains_any(&normalized, &["desktop", "laptop", "notebook", "workstation", "pc-", "macbook"]) {
        (DeviceCategory::Computer, "Probable computer", 50)
    } else {
        return None;
    };

    let _ = label;
    Some(DeviceCategoryHint {
        category,
        confidence,
        evidence: vec![format!("Hostname pattern matched: {normalized}")],
    })
}

fn contains_any(value: &str, patterns: &[&str]) -> bool {
    patterns.iter().any(|pattern| value.contains(pattern))
}

/// Creates a low-confidence hint from vendor metadata supplied by another source.
#[must_use]
pub fn vendor_hint(vendor: &str) -> Option<IdentificationHint> {
    let vendor = vendor.trim();
    if vendor.is_empty() {
        return None;
    }
    IdentificationHint::new(
        vendor,
        35,
        vec!["Vendor metadata supplied by an external/local source".to_owned()],
    )
}

fn normalize_mac(value: &str) -> Option<String> {
    let compact = match value.len() {
        12 if value.bytes().all(|byte| byte.is_ascii_hexdigit()) => value.to_owned(),
        17 if value
            .as_bytes()
            .get(2)
            .is_some_and(|separator| *separator == b':' || *separator == b'-') =>
        {
            let separator = value.as_bytes()[2];
            if value.as_bytes().iter().enumerate().any(|(index, byte)| {
                if index % 3 == 2 {
                    *byte != separator
                } else {
                    !byte.is_ascii_hexdigit()
                }
            }) {
                return None;
            }
            value
                .chars()
                .filter(|character| *character != char::from(separator))
                .collect()
        }
        14 if value.as_bytes().get(4) == Some(&b'.') && value.as_bytes().get(9) == Some(&b'.') => {
            let bytes = value.as_bytes();
            if bytes.iter().enumerate().any(|(index, byte)| {
                if index == 4 || index == 9 {
                    *byte != b'.'
                } else {
                    !byte.is_ascii_hexdigit()
                }
            }) {
                return None;
            }
            value
                .chars()
                .filter(|character| *character != '.')
                .collect()
        }
        _ => return None,
    };

    (compact.len() == 12).then(|| compact.to_ascii_uppercase())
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
        assert!(vendor_from_mac("001A2B000001").is_some());
        assert!(vendor_from_mac("001A.2B00.0001").is_some());
        assert!(vendor_from_mac("00-1A-2B-00-00-01").is_some());
    }

    #[test]
    fn classifies_local_global_and_multicast_addresses() {
        assert_eq!(mac_address_kind("00:1b:63:aa:bb:cc"), Some(MacAddressKind::GloballyAdministered));
        assert_eq!(mac_address_kind("02:00:00:00:00:01"), Some(MacAddressKind::LocallyAdministered));
        assert_eq!(mac_address_kind("01:00:5e:00:00:01"), Some(MacAddressKind::Multicast));
        assert_eq!(mac_address_kind("not-a-mac"), None);
    }

    #[test]
    fn rejects_mixed_separators_invalid_and_unreliable_addresses() {
        assert!(vendor_from_mac("00:1A-2B:00-00:01").is_none());
        assert!(vendor_from_mac("not-a-mac").is_none());
        assert!(vendor_from_mac("02:00:00:00:00:01").is_none());
        assert!(vendor_from_mac("01:1B:63:AA:BB:CC").is_none());
        assert!(vendor_hint("  ").is_none());
    }
}
