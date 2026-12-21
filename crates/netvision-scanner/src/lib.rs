//! Discovery orchestration for networks the operator owns or may assess.
//! No packets are sent by this crate yet. Future discovery requires explicit scope.
use netvision_core::DeviceObservation;

/// Explicit inclusive IPv4 target range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizedScope {
    /// First IPv4 address.
    pub start: std::net::Ipv4Addr,
    /// Last IPv4 address.
    pub end: std::net::Ipv4Addr,
}
impl AuthorizedScope {
    /// Creates a range only when its endpoints are ordered.
    pub fn new(start: std::net::Ipv4Addr, end: std::net::Ipv4Addr) -> Option<Self> {
        (u32::from(start) <= u32::from(end)).then_some(Self { start, end })
    }
}
/// Result of a discovery run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiscoveryReport {
    /// Devices observed during the run.
    pub devices: Vec<DeviceObservation>,
}
/// Discovery engine placeholder; construction performs no network activity.
#[derive(Debug, Default)]
pub struct DiscoveryEngine;
impl DiscoveryEngine {
    /// Creates an empty engine.
    pub fn new() -> Self { Self }
    /// Returns an empty report until a platform backend exists.
    pub fn discover(&self, _scope: &AuthorizedScope) -> DiscoveryReport {
        DiscoveryReport::default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_reversed_scope() {
        assert!(AuthorizedScope::new("192.168.1.1".parse().unwrap(), "192.168.1.20".parse().unwrap()).is_some());
        assert!(AuthorizedScope::new("192.168.1.20".parse().unwrap(), "192.168.1.1".parse().unwrap()).is_none());
    }
}
