//! Conservative device-identification helpers.
//! Vendor matches are clues, never proof of an exact device model.
use netvision_core::IdentificationHint;

/// Creates a low-confidence hint from a vendor string supplied by a trusted source.
pub fn vendor_hint(vendor: &str) -> Option<IdentificationHint> {
    let vendor = vendor.trim();
    if vendor.is_empty() { return None; }
    IdentificationHint::new(
        vendor,
        35,
        vec!["Vendor metadata supplied by an external/local source".to_owned()],
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_empty_vendor_names() {
        assert!(vendor_hint("  ").is_none());
        assert_eq!(vendor_hint("Example Vendor").unwrap().confidence, 35);
    }
}
