//! Persistent device identity management.
//!
//! Provides globally unique, cryptographic device identification that remains stable across
//! app restarts and network interface changes, separate from mutable hostnames or display names.

use crate::config::DropitConfig;
use crate::error::{DropitError, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// A strongly typed unique identifier for a Dropit device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DeviceId(Uuid);

impl DeviceId {
    /// Generates a new random cryptographically secure device identifier.
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Parses a device identifier from its string representation.
    pub fn parse(s: &str) -> Result<Self> {
        Uuid::parse_str(s)
            .map(Self)
            .map_err(|e| DropitError::Identity(format!("Invalid device UUID format: {e}")))
    }

    /// Returns the raw UUID reference.
    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Represents the persistent local identity of a Dropit instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceIdentity {
    /// Unique immutable device ID.
    pub id: DeviceId,

    /// Human-friendly display name (e.g. "Workstation Laptop").
    pub display_name: String,

    /// Operating system / platform identifier.
    pub platform: String,

    /// Timestamp when this identity was first created.
    pub created_at: DateTime<Utc>,
}

impl DeviceIdentity {
    /// Creates a brand new device identity with the given display name.
    pub fn new(display_name: String) -> Self {
        let platform = std::env::consts::OS.to_string();
        Self {
            id: DeviceId::generate(),
            display_name,
            platform,
            created_at: Utc::now(),
        }
    }

    /// Resolves the default identity storage path (`identity.json`).
    pub fn identity_file_path() -> Result<PathBuf> {
        Ok(DropitConfig::config_dir()?.join("identity.json"))
    }

    /// Loads an existing identity from the specified path or creates and saves a new one.
    pub async fn load_or_create(path: &Path, default_name: Option<&str>) -> Result<Self> {
        if tokio::fs::try_exists(path).await.unwrap_or(false) {
            let data = tokio::fs::read(path).await?;
            let identity: Self = serde_json::from_slice(&data)?;
            return Ok(identity);
        }

        // Determine fallback display name
        let name = default_name.map(ToString::to_string).unwrap_or_else(|| {
            hostname::get()
                .map(|h| h.to_string_lossy().into_owned())
                .unwrap_or_else(|_| "Dropit Peer".to_string())
        });

        let identity = Self::new(name);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let serialized = serde_json::to_vec_pretty(&identity)?;
        tokio::fs::write(path, serialized).await?;
        Ok(identity)
    }
}

// Minimal hostname helper to avoid unnecessary external crate if possible
mod hostname {
    use std::ffi::OsString;
    pub fn get() -> std::io::Result<OsString> {
        // Read from /proc/sys/kernel/hostname on Linux or fallback to env var
        if let Ok(name) = std::fs::read_to_string("/proc/sys/kernel/hostname") {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                return Ok(OsString::from(trimmed));
            }
        }
        if let Ok(name) = std::env::var("HOSTNAME").or_else(|_| std::env::var("HOST")) {
            if !name.trim().is_empty() {
                return Ok(OsString::from(name.trim()));
            }
        }
        Ok(OsString::from("Dropit Device"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_identity_generation_and_persistence() {
        let temp_dir = tempdir().expect("failed to create temp dir");
        let identity_file = temp_dir.path().join("identity.json");

        let identity1 = DeviceIdentity::load_or_create(&identity_file, Some("Test Device"))
            .await
            .expect("failed to create identity");

        assert_eq!(identity1.display_name, "Test Device");

        // Reload should return identical device id
        let identity2 = DeviceIdentity::load_or_create(&identity_file, Some("Different Name"))
            .await
            .expect("failed to load identity");

        assert_eq!(identity1.id, identity2.id);
        assert_eq!(identity1.created_at, identity2.created_at);
    }
}
