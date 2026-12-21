//! Shared, platform-independent domain types.

/// A validated IPv4 or IPv6 address.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IpAddress(String);
impl IpAddress {
    /// Parses and validates an IP address.
    pub fn parse(value: impl Into<String>) -> Result<Self, std::net::AddrParseError> {
        let value = value.into();
        value.parse::<std::net::IpAddr>()?;
        Ok(Self(value))
    }
    /// Returns the address text.
    pub fn as_str(&self) -> &str { &self.0 }
}

/// A network interface visible to the local operating system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkInterface {
    /// Operating-system interface name.
    pub name: String,
    /// Assigned addresses, if available.
    pub addresses: Vec<IpAddress>,
    /// Whether the interface is reported as up.
    pub is_up: bool,
}

/// A device observation from an authorized network.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceObservation {
    /// Observed IP address.
    pub address: IpAddress,
    /// Hardware address, if supplied by a trusted local source.
    pub mac_address: Option<String>,
    /// Hostname, if available.
    pub hostname: Option<String>,
    /// Observation time as Unix seconds.
    pub observed_at_unix: u64,
}

/// A confidence-qualified identification hint, not a definitive model claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentificationHint {
    /// Human-readable hint.
    pub label: String,
    /// Confidence from 0 to 100.
    pub confidence: u8,
    /// Evidence supporting the hint.
    pub evidence: Vec<String>,
}
impl IdentificationHint {
    /// Creates a hint if its confidence is in the range 0..=100.
    pub fn new(label: impl Into<String>, confidence: u8, evidence: Vec<String>) -> Option<Self> {
        (confidence <= 100).then(|| Self { label: label.into(), confidence, evidence })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_ip_addresses() {
        assert!(IpAddress::parse("192.168.1.1").is_ok());
        assert!(IpAddress::parse("2001:db8::1").is_ok());
        assert!(IpAddress::parse("not-an-ip").is_err());
    }
    #[test]
    fn rejects_invalid_confidence() {
        assert!(IdentificationHint::new("Example", 101, vec![]).is_none());
    }
}
