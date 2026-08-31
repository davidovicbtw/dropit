//! Configuration structures and path resolution utilities for Dropit.
//!
//! Manages default ports, download destination directories, chunk sizes, and
//! persistence of user settings across sessions.

use crate::error::{DropitError, Result};
use directories::{ProjectDirs, UserDirs};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Default UDP port used for peer beacon broadcasting and listener.
pub const DEFAULT_DISCOVERY_PORT: u16 = 52414;

/// Default TCP port used for transfer connections.
pub const DEFAULT_TRANSFER_PORT: u16 = 52415;

/// Default streaming buffer chunk size (64 KiB).
pub const DEFAULT_CHUNK_SIZE: usize = 64 * 1024;

/// Main application configuration options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropitConfig {
    /// Port used for UDP peer discovery beaconing.
    pub discovery_port: u16,

    /// Port on which the TCP transfer server listens for incoming connections.
    pub transfer_port: u16,

    /// Directory where accepted incoming files will be stored.
    pub download_dir: PathBuf,

    /// Maximum chunk size in bytes when streaming files over TCP.
    pub chunk_size: usize,

    /// Whether incoming transfer requests should be automatically accepted (not recommended for public networks).
    pub auto_accept: bool,

    /// Optional custom display name for this device.
    pub custom_display_name: Option<String>,
}

impl Default for DropitConfig {
    fn default() -> Self {
        let download_dir = UserDirs::new()
            .and_then(|dirs| dirs.download_dir().map(|p| p.join("Dropit")))
            .unwrap_or_else(|| PathBuf::from("downloads"));

        Self {
            discovery_port: DEFAULT_DISCOVERY_PORT,
            transfer_port: DEFAULT_TRANSFER_PORT,
            download_dir,
            chunk_size: DEFAULT_CHUNK_SIZE,
            auto_accept: false,
            custom_display_name: None,
        }
    }
}

impl DropitConfig {
    /// Resolves the standard configuration directory for Dropit according to OS conventions.
    pub fn config_dir() -> Result<PathBuf> {
        ProjectDirs::from("com", "dropit", "dropit")
            .map(|dirs| dirs.config_dir().to_path_buf())
            .ok_or_else(|| {
                DropitError::Config("Failed to determine user configuration directory".to_string())
            })
    }

    /// Resolves the default configuration file path (`config.json`).
    pub fn config_file_path() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("config.json"))
    }
}
