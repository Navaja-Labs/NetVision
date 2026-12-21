//! Read-only operating-system integration for local network metadata.
use get_if_addrs::get_if_addrs;
use netvision_core::{IpAddress, NetworkInterface};
use std::collections::BTreeMap;

/// Provides local network-interface metadata.
pub trait InterfaceProvider {
    /// Returns interfaces visible to the current process.
    ///
    /// # Errors
    ///
    /// Returns PlatformError if the operating system cannot enumerate interfaces.
    fn list_interfaces(&self) -> Result<Vec<NetworkInterface>, PlatformError>;
}

/// Native interface provider for supported desktop operating systems.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemInterfaceProvider;

impl SystemInterfaceProvider {
    /// Creates the native provider without performing system calls.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl InterfaceProvider for SystemInterfaceProvider {
    fn list_interfaces(&self) -> Result<Vec<NetworkInterface>, PlatformError> {
        let system_interfaces = get_if_addrs()
            .map_err(|error| PlatformError::OperationFailed(error.to_string()))?;
        let mut interfaces: BTreeMap<String, NetworkInterface> = BTreeMap::new();

        for interface in system_interfaces {
            let address = match interface.addr {
                get_if_addrs::IfAddr::V4(addr) => addr.ip.to_string(),
                get_if_addrs::IfAddr::V6(addr) => addr.ip.to_string(),
            };
            let parsed = IpAddress::parse(address)
                .map_err(|error| PlatformError::OperationFailed(error.to_string()))?;
            let entry = interfaces.entry(interface.name.clone()).or_insert_with(|| NetworkInterface {
                name: interface.name,
                addresses: Vec::new(),
                // This portable API reports addresses, not administrative/link state.
                is_up: None,
            });
            if !entry.addresses.contains(&parsed) {
                entry.addresses.push(parsed);
            }
        }

        Ok(interfaces.into_values().collect())
    }
}

/// Errors returned by platform collectors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    /// Capability is not implemented on this platform.
    Unsupported,
    /// The operating system denied access.
    PermissionDenied,
    /// A platform API failed.
    OperationFailed(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_provider_returns_valid_local_addresses() {
        let result = SystemInterfaceProvider::new().list_interfaces();
        assert!(result.is_ok(), "interface enumeration failed: {result:?}");
        for interface in result.unwrap() {
            assert!(!interface.name.is_empty());
            for address in interface.addresses {
                assert!(address.as_str().parse::<std::net::IpAddr>().is_ok());
            }
        }
    }

    #[test]
    fn provider_does_not_fabricate_link_state() {
        let interfaces = SystemInterfaceProvider::new().list_interfaces().unwrap();
        assert!(interfaces.iter().all(|interface| interface.is_up.is_none()));
    }
}
