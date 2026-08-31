//! Error types and result aliases for the Dropit engine.
//!
//! Provides strongly typed, recoverable error definitions categorized by subsystem
//! (discovery, protocol framing, network transport, filesystem sanitization, and transfer validation).

use std::path::PathBuf;
use thiserror::Error;

/// The top-level error type representing any failure occurring within Dropit.
#[derive(Debug, Error)]
pub enum DropitError {
    /// Errors related to configuration loading or persistence.
    #[error("Configuration error: {0}")]
    Config(String),

    /// Errors related to persistent device identity generation or retrieval.
    #[error("Identity error: {0}")]
    Identity(String),

    /// Errors occurring during peer discovery or UDP beaconing.
    #[error("Discovery error: {0}")]
    Discovery(String),

    /// Errors occurring during network connection establishment or socket operations.
    #[error("Network I/O error: {0}")]
    Network(#[from] std::io::Error),

    /// Errors occurring during message serialization or framing.
    #[error("Protocol serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Protocol violation or malformed packet error.
    #[error("Protocol violation: {0}")]
    Protocol(String),

    /// Errors occurring when validating untrusted paths or during filesystem operations.
    #[error("Filesystem safety violation for path '{path}': {reason}")]
    Filesystem {
        /// The problematic path that failed validation.
        path: PathBuf,
        /// The specific security or format constraint that was violated.
        reason: String,
    },

    /// Cryptographic integrity hash mismatch.
    #[error("Integrity check failed for file '{file}': expected SHA-256 {expected}, calculated {actual}")]
    IntegrityMismatch {
        /// The relative path or name of the corrupted file.
        file: String,
        /// The expected hexadecimal SHA-256 hash.
        expected: String,
        /// The actual calculated hexadecimal SHA-256 hash.
        actual: String,
    },

    /// The remote peer rejected the transfer request.
    #[error("Transfer was declined by peer '{peer_id}': {reason}")]
    TransferDeclined {
        /// Identifier of the peer that declined the transfer.
        peer_id: String,
        /// The optional reason provided by the peer.
        reason: String,
    },

    /// The transfer was cancelled either locally or by the remote peer.
    #[error("Transfer cancelled: {0}")]
    TransferCancelled(String),

    /// The specified peer could not be found or is unreachable.
    #[error("Peer not found: {0}")]
    PeerNotFound(String),

    /// General operational failure.
    #[error("Internal engine error: {0}")]
    Internal(String),
}

/// Convenience alias for `Result<T, DropitError>`.
pub type Result<T> = std::result::Result<T, DropitError>;
