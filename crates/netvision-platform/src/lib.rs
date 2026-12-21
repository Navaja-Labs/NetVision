//! Operating-system integration boundaries.
//! Concrete Linux, Windows, and Android collectors will live behind these APIs.
use netvision_core::NetworkInterface;

/// Provides local network-interface metadata.
pub trait InterfaceProvider {
    /// Returns interfaces visible to the current process.
    fn list_interfaces(&self) -> Result<Vec<NetworkInterface>, PlatformError>;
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
