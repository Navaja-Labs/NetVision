//! Shared, platform-independent domain types.

/// A validated IPv4 or IPv6 address represented in canonical text form.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IpAddress(String);

impl IpAddress {
    /// Parses and validates an IP address, storing its canonical representation.
    ///
    /// # Errors
    ///
    /// Returns std::net::AddrParseError when the input is not a valid IP address.
    #[must_use]
    pub fn parse(value: impl Into<String>) -> Result<Self, std::net::AddrParseError> {
        let parsed = value.into().parse::<std::net::IpAddr>()?;
        Ok(Self(parsed.to_string()))
    }

    /// Returns the canonical address text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Physical or virtual connection type reported by the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceConnectionType {
    /// Wireless network interface.
    Wifi,
    /// Wired Ethernet network interface.
    Ethernet,
    /// Local loopback interface.
    Loopback,
    /// Interface using another known or unclassified medium.
    Other,
    /// The operating system did not provide enough information to classify it.
    Unknown,
}

/// A network interface visible to the local operating system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkInterface {
    /// Operating-system interface name.
    pub name: String,
    /// Assigned IPv4 and IPv6 addresses, if available.
    pub addresses: Vec<IpAddress>,
    /// Interface state; None means the platform API did not report it.
    pub is_up: Option<bool>,
    /// MAC address reported by the operating system.
    pub mac_address: Option<String>,
    /// Connection medium reported by the operating system.
    pub connection_type: InterfaceConnectionType,
    /// Negotiated link rate in Mbps, not measured internet throughput.
    pub link_speed_mbps: Option<u32>,
}

/// A point-in-time observation of a device on a network.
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

/// A tentative device-identification result with supporting evidence.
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
    #[must_use]
    pub fn new(label: impl Into<String>, confidence: u8, evidence: Vec<String>) -> Option<Self> {
        (confidence <= 100).then(|| Self {
            label: label.into(),
            confidence,
            evidence,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_canonicalizes_ip_addresses() {
        assert_eq!(
            IpAddress::parse("192.168.1.1").unwrap().as_str(),
            "192.168.1.1"
        );
        assert_eq!(
            IpAddress::parse("2001:0db8:0:0:0:0:0:1").unwrap().as_str(),
            "2001:db8::1"
        );
        assert!(IpAddress::parse("not-an-ip").is_err());
    }

    #[test]
    fn rejects_invalid_confidence() {
        assert!(IdentificationHint::new("Example", 101, vec![]).is_none());
    }
}
