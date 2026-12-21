//! Persistence boundary. SQLite is planned after schema and retention design.
use netvision_core::DeviceObservation;

/// Storage interface for device observations.
pub trait ObservationStore {
    /// Persists one observation.
    fn save(&mut self, observation: &DeviceObservation) -> Result<(), StorageError>;
    /// Lists stored observations.
    fn list(&self) -> Result<Vec<DeviceObservation>, StorageError>;
}
/// Storage operation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    /// Backend has not been configured or implemented.
    NotConfigured,
    /// Backend-specific failure.
    Backend(String),
}
