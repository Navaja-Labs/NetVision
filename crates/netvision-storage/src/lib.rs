//! Local SQLite persistence for device observations.
//!
//! The database stays on the user's machine. This crate performs no network activity.
use netvision_core::{DeviceObservation, IpAddress};
use rusqlite::{params, Connection};
use std::path::Path;

/// SQLite-backed observation history.
pub struct SqliteObservationStore {
    connection: Connection,
}

/// Storage operation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    /// SQLite or filesystem operation failed.
    Backend(String),
    /// Timestamp cannot be represented by SQLite's signed integer type.
    InvalidTimestamp,
}

impl SqliteObservationStore {
    /// Opens or creates a database at the supplied path.
    ///
    /// # Errors
    ///
    /// Returns StorageError::Backend if the database cannot be opened or initialized.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let connection = Connection::open(path).map_err(backend_error)?;
        Self::from_connection(connection)
    }

    /// Creates an in-memory database for tests and ephemeral use.
    ///
    /// # Errors
    ///
    /// Returns StorageError::Backend if SQLite cannot initialize the database.
    pub fn in_memory() -> Result<Self, StorageError> {
        Self::from_connection(Connection::open_in_memory().map_err(backend_error)?)
    }

    fn from_connection(connection: Connection) -> Result<Self, StorageError> {
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS observations (
                id INTEGER PRIMARY KEY,
                ip_address TEXT NOT NULL,
                mac_address TEXT,
                hostname TEXT,
                observed_at_unix INTEGER NOT NULL CHECK (observed_at_unix >= 0)
            );
            CREATE INDEX IF NOT EXISTS idx_observations_time
                ON observations(observed_at_unix, id);",
        ).map_err(backend_error)?;
        Ok(Self { connection })
    }

    /// Appends one observation to the local history.
    ///
    /// # Errors
    ///
    /// Returns InvalidTimestamp if the timestamp exceeds SQLite's signed integer range,
    /// or Backend if insertion fails.
    pub fn save(&mut self, observation: &DeviceObservation) -> Result<(), StorageError> {
        let timestamp = i64::try_from(observation.observed_at_unix)
            .map_err(|_| StorageError::InvalidTimestamp)?;
        self.connection.execute(
            "INSERT INTO observations (ip_address, mac_address, hostname, observed_at_unix)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                observation.address.as_str(),
                observation.mac_address.as_deref(),
                observation.hostname.as_deref(),
                timestamp
            ],
        ).map_err(backend_error)?;
        Ok(())
    }

    /// Returns all observations in chronological order.
    ///
    /// # Errors
    ///
    /// Returns StorageError::Backend if querying or decoding stored data fails.
    pub fn list(&self) -> Result<Vec<DeviceObservation>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT ip_address, mac_address, hostname, observed_at_unix
             FROM observations ORDER BY observed_at_unix ASC, id ASC",
        ).map_err(backend_error)?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, i64>(3)?,
            ))
        }).map_err(backend_error)?;

        let mut observations = Vec::new();
        for row in rows {
            let (ip, mac_address, hostname, timestamp) = row.map_err(backend_error)?;
            let address = IpAddress::parse(ip)
                .map_err(|error| StorageError::Backend(error.to_string()))?;
            let observed_at_unix = u64::try_from(timestamp)
                .map_err(|_| StorageError::Backend("negative timestamp in database".into()))?;
            observations.push(DeviceObservation {
                address,
                mac_address,
                hostname,
                observed_at_unix,
            });
        }
        Ok(observations)
    }
}

fn backend_error(error: rusqlite::Error) -> StorageError {
    StorageError::Backend(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_and_reads_observation_history_in_chronological_order() {
        let mut store = SqliteObservationStore::in_memory().unwrap();
        let later = DeviceObservation {
            address: IpAddress::parse("192.168.1.10").unwrap(),
            mac_address: Some("00:1B:63:AA:BB:CC".into()),
            hostname: Some("workstation".into()),
            observed_at_unix: 1_735_000_001,
        };
        let earlier = DeviceObservation {
            observed_at_unix: 1_735_000_000,
            ..later.clone()
        };

        store.save(&later).unwrap();
        store.save(&earlier).unwrap();
        assert_eq!(store.list().unwrap(), vec![earlier, later]);
    }

    #[test]
    fn rejects_timestamp_overflow() {
        let mut store = SqliteObservationStore::in_memory().unwrap();
        let observation = DeviceObservation {
            address: IpAddress::parse("2001:db8::1").unwrap(),
            mac_address: None,
            hostname: None,
            observed_at_unix: u64::MAX,
        };
        assert_eq!(store.save(&observation), Err(StorageError::InvalidTimestamp));
    }
}
