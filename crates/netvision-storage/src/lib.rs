//! Local SQLite persistence for device observations.
//!
//! The database stays on the user's machine. This crate performs no network activity.
use netvision_core::{DeviceObservation, IpAddress};
use rusqlite::{Connection, params};
use std::path::Path;

/// SQLite-backed observation history.
pub struct SqliteObservationStore {
    connection: Connection,
}

/// Aggregated first/last-seen information for one observed IP address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceHistorySummary {
    /// Observed IP address.
    pub address: IpAddress,
    /// Earliest recorded observation time as Unix seconds.
    pub first_seen_unix: u64,
    /// Latest recorded observation time as Unix seconds.
    pub last_seen_unix: u64,
    /// Number of stored observations for this IP address.
    pub observation_count: u64,
    /// Most recently recorded MAC address, if available.
    pub last_mac_address: Option<String>,
}

/// Storage operation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    /// SQLite or filesystem operation failed.
    Backend(String),
    /// Timestamp cannot be represented by SQLite's signed integer type.
    InvalidTimestamp,
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Backend(message) => formatter.write_str(message),
            Self::InvalidTimestamp => {
                formatter.write_str("observation timestamp exceeds SQLite's supported range")
            }
        }
    }
}

impl std::error::Error for StorageError {}

impl SqliteObservationStore {
    /// Opens or creates a database at the supplied path.
    ///
    /// # Errors
    ///
    /// Returns `StorageError::Backend` if the database cannot be opened or initialized.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let connection = Connection::open(path).map_err(|error| backend_error(&error))?;
        Self::from_connection(connection)
    }

    /// Creates an in-memory database for tests and ephemeral use.
    ///
    /// # Errors
    ///
    /// Returns `StorageError::Backend` if SQLite cannot initialize the database.
    pub fn in_memory() -> Result<Self, StorageError> {
        Self::from_connection(Connection::open_in_memory().map_err(|error| backend_error(&error))?)
    }

    fn from_connection(connection: Connection) -> Result<Self, StorageError> {
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS observations (
                id INTEGER PRIMARY KEY,
                ip_address TEXT NOT NULL,
                mac_address TEXT,
                hostname TEXT,
                observed_at_unix INTEGER NOT NULL CHECK (observed_at_unix >= 0)
            );
            CREATE INDEX IF NOT EXISTS idx_observations_time
                ON observations(observed_at_unix, id);
            CREATE INDEX IF NOT EXISTS idx_observations_ip_time
                ON observations(ip_address, observed_at_unix DESC, id DESC);",
            )
            .map_err(|error| backend_error(&error))?;
        Ok(Self { connection })
    }

    /// Appends one observation to the local history.
    ///
    /// # Errors
    ///
    /// Returns `InvalidTimestamp` if the timestamp exceeds SQLite's signed integer range,
    /// or `Backend` if insertion fails.
    pub fn save(&mut self, observation: &DeviceObservation) -> Result<(), StorageError> {
        let timestamp = i64::try_from(observation.observed_at_unix)
            .map_err(|_| StorageError::InvalidTimestamp)?;
        self.connection
            .execute(
                "INSERT INTO observations (ip_address, mac_address, hostname, observed_at_unix)
             VALUES (?1, ?2, ?3, ?4)",
                params![
                    observation.address.as_str(),
                    observation.mac_address.as_deref(),
                    observation.hostname.as_deref(),
                    timestamp
                ],
            )
            .map_err(|error| backend_error(&error))?;
        Ok(())
    }

    /// Returns one aggregated first-seen/last-seen summary per IP address.
    ///
    /// # Errors
    ///
    /// Returns `StorageError::Backend` if querying or decoding stored data fails.
    pub fn summary(&self) -> Result<Vec<DeviceHistorySummary>, StorageError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT ip_address, MIN(observed_at_unix), MAX(observed_at_unix), COUNT(*),
                (SELECT latest.mac_address FROM observations AS latest
                 WHERE latest.ip_address = observations.ip_address
                 ORDER BY latest.observed_at_unix DESC, latest.id DESC LIMIT 1)
             FROM observations
             GROUP BY ip_address
             ORDER BY MAX(observed_at_unix) DESC",
            )
            .map_err(|error| backend_error(&error))?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            })
            .map_err(|error| backend_error(&error))?;
        let mut summaries = Vec::new();
        for row in rows {
            let (ip, first_seen, last_seen, count, last_mac_address) =
                row.map_err(|error| backend_error(&error))?;
            summaries.push(DeviceHistorySummary {
                address: IpAddress::parse(ip)
                    .map_err(|error| StorageError::Backend(error.to_string()))?,
                first_seen_unix: u64::try_from(first_seen)
                    .map_err(|_| StorageError::Backend("negative first-seen timestamp".into()))?,
                last_seen_unix: u64::try_from(last_seen)
                    .map_err(|_| StorageError::Backend("negative last-seen timestamp".into()))?,
                observation_count: u64::try_from(count)
                    .map_err(|_| StorageError::Backend("negative observation count".into()))?,
                last_mac_address,
            });
        }
        Ok(summaries)
    }

    /// Returns all observations in chronological order.
    ///
    /// # Errors
    ///
    /// Returns `StorageError::Backend` if querying or decoding stored data fails.
    pub fn list(&self) -> Result<Vec<DeviceObservation>, StorageError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT ip_address, mac_address, hostname, observed_at_unix
             FROM observations ORDER BY observed_at_unix ASC, id ASC",
            )
            .map_err(|error| backend_error(&error))?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            })
            .map_err(|error| backend_error(&error))?;

        let mut observations = Vec::new();
        for row in rows {
            let (ip, mac_address, hostname, timestamp) = row.map_err(|error| backend_error(&error))?;
            let address =
                IpAddress::parse(ip).map_err(|error| StorageError::Backend(error.to_string()))?;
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

fn backend_error(error: &rusqlite::Error) -> StorageError {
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
    fn summarizes_first_last_seen_and_observation_count() {
        let mut store = SqliteObservationStore::in_memory().unwrap();
        let observation = DeviceObservation {
            address: IpAddress::parse("192.168.1.20").unwrap(),
            mac_address: Some("00:1B:63:AA:BB:CC".into()),
            hostname: None,
            observed_at_unix: 100,
        };
        store.save(&observation).unwrap();
        store
            .save(&DeviceObservation {
                observed_at_unix: 200,
                ..observation.clone()
            })
            .unwrap();
        let summary = store.summary().unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].first_seen_unix, 100);
        assert_eq!(summary[0].last_seen_unix, 200);
        assert_eq!(summary[0].observation_count, 2);
        assert_eq!(
            summary[0].last_mac_address.as_deref(),
            Some("00:1B:63:AA:BB:CC")
        );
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
        assert_eq!(
            store.save(&observation),
            Err(StorageError::InvalidTimestamp)
        );
    }
}
