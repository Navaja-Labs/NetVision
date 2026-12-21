//! Conservative discovery data structures for explicitly authorized local networks.
//!
//! This crate currently validates scope only. It does not send probes or scan hosts.
use netvision_core::DeviceObservation;
use std::net::Ipv4Addr;

/// Maximum IPv4 range size accepted by the future discovery backend.
pub const MAX_SCOPE_ADDRESSES: u32 = 4_096;

/// Explicit inclusive IPv4 target range.
///
/// Fields are private so callers cannot bypass the range-order and size checks
/// performed by `AuthorizedScope::new`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizedScope {
    start: Ipv4Addr,
    end: Ipv4Addr,
}

impl AuthorizedScope {
    /// Creates a bounded range only when endpoints are ordered and the range is small.
    #[must_use]
    pub fn new(start: Ipv4Addr, end: Ipv4Addr) -> Option<Self> {
        let first = u32::from(start);
        let last = u32::from(end);
        let count = last.checked_sub(first)?.checked_add(1)?;
        (count <= MAX_SCOPE_ADDRESSES).then_some(Self { start, end })
    }

    /// Returns the first IPv4 address in this inclusive scope.
    #[must_use]
    pub const fn start(&self) -> Ipv4Addr {
        self.start
    }

    /// Returns the last IPv4 address in this inclusive scope.
    #[must_use]
    pub const fn end(&self) -> Ipv4Addr {
        self.end
    }

    /// Number of IPv4 addresses in this inclusive scope.
    #[must_use]
    pub fn address_count(&self) -> u32 {
        u32::from(self.end) - u32::from(self.start) + 1
    }

    /// Returns whether an IPv4 address is inside this scope.
    #[must_use]
    pub fn contains(&self, address: Ipv4Addr) -> bool {
        (u32::from(self.start)..=u32::from(self.end)).contains(&u32::from(address))
    }
}

/// Result of a discovery run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiscoveryReport {
    /// Devices observed during the run.
    pub devices: Vec<DeviceObservation>,
    /// Human-readable note about source and limitations.
    pub source_note: String,
}

/// Discovery engine placeholder; construction performs no network activity.
#[derive(Debug, Default)]
pub struct DiscoveryEngine;

impl DiscoveryEngine {
    /// Creates an empty engine.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Returns an empty report until a passive platform backend exists.
    ///
    /// No packets are sent by this implementation.
    #[must_use]
    pub fn discover(&self, _scope: &AuthorizedScope) -> DiscoveryReport {
        DiscoveryReport {
            devices: Vec::new(),
            source_note: "No discovery backend is enabled; no network packets were sent."
                .to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_scope_size_order_and_membership() {
        let first = Ipv4Addr::new(192, 168, 1, 1);
        let last = Ipv4Addr::new(192, 168, 1, 20);
        let scope = AuthorizedScope::new(first, last).unwrap();
        assert_eq!(scope.start(), first);
        assert_eq!(scope.end(), last);
        assert_eq!(scope.address_count(), 20);
        assert!(scope.contains(Ipv4Addr::new(192, 168, 1, 10)));
        assert!(!scope.contains(Ipv4Addr::new(192, 168, 2, 10)));
        assert!(AuthorizedScope::new(last, first).is_none());
    }

    #[test]
    fn rejects_oversized_scope() {
        assert!(
            AuthorizedScope::new(Ipv4Addr::new(10, 0, 0, 0), Ipv4Addr::new(10, 0, 255, 255))
                .is_none()
        );
    }

    #[test]
    fn reports_that_no_discovery_was_performed() {
        let scope = AuthorizedScope::new(
            Ipv4Addr::new(192, 168, 1, 1),
            Ipv4Addr::new(192, 168, 1, 10),
        )
        .unwrap();
        let report = DiscoveryEngine::new().discover(&scope);
        assert_eq!(report.devices, Vec::<DeviceObservation>::new());
        assert!(report.source_note.contains("no network packets"));
    }
}
