//! Strongly typed wire protocol messages for Dropit.
//!
//! Defines the complete set of control and data messages exchanged between peers
//! during handshake, transfer negotiation, streaming, verification, and teardown.

use crate::identity::DeviceId;
use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// Current supported protocol version.
pub const PROTOCOL_VERSION: u32 = 1;

/// Unique identifier for an end-to-end multi-file transfer session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TransferId(Uuid);

impl TransferId {
    /// Generates a new random transfer ID.
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }

    /// Parses a transfer ID from its string representation.
    pub fn parse(s: &str) -> Result<Self, uuid::Error> {
        Uuid::parse_str(s).map(Self)
    }

    /// Returns the raw UUID reference.
    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl fmt::Display for TransferId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Metadata describing a single file scheduled for transfer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileMetadata {
    /// Unique identifier for this file within the transfer session.
    pub file_id: u32,

    /// Relative sanitized file path (e.g. "documents/report.pdf" or "photo.png").
    pub relative_path: String,

    /// Total size in bytes.
    pub size: u64,

    /// Expected hexadecimal SHA-256 integrity hash.
    pub sha256: String,
}

/// High-level protocol messages exchanged across the TCP stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ProtocolMessage {
    /// Initial handshake sent by the connecting peer.
    Hello {
        /// Version of the Dropit wire protocol supported by the client.
        protocol_version: u32,
        /// Persistent ID of the connecting peer.
        sender_id: DeviceId,
        /// Human-readable display name.
        display_name: String,
    },

    /// Handshake acknowledgment returned by the listener.
    HelloAck {
        /// Whether the connection handshake is accepted.
        accepted: bool,
        /// Optional message or reason if rejected.
        message: Option<String>,
    },

    /// Request to initiate a file transfer.
    TransferRequest {
        /// Unique ID for this transfer session.
        transfer_id: TransferId,
        /// Persistent ID of the sending peer.
        sender_id: DeviceId,
        /// Display name of the sending peer.
        sender_name: String,
        /// Combined size of all files in this transfer.
        total_bytes: u64,
        /// List of files and their checksums.
        files: Vec<FileMetadata>,
    },

    /// Response indicating whether the receiver accepts or declines the transfer.
    TransferResponse {
        /// Corresponding transfer ID.
        transfer_id: TransferId,
        /// `true` if accepted by user, `false` if declined.
        accepted: bool,
        /// Optional explanation for why the transfer was declined.
        reason: Option<String>,
    },

    /// Announces the start of streaming a particular file.
    FileStart {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// File ID being started.
        file_id: u32,
    },

    /// A chunk of file payload data.
    DataChunk {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// File ID this chunk belongs to.
        file_id: u32,
        /// Byte offset in the destination file.
        offset: u64,
        /// Binary payload encoded in Base64 for JSON serialization compatibility.
        data_base64: String,
    },

    /// Signals that streaming for the specified file has completed.
    FileEnd {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// Completed file ID.
        file_id: u32,
        /// Full file SHA-256 hash calculated by the sender during streaming.
        sha256: String,
    },

    /// Signals that all files in the transfer session were transmitted and verified.
    TransferComplete {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// Overall success flag.
        success: bool,
        /// Optional completion summary or error note.
        message: Option<String>,
    },

    /// Aborts an active transfer immediately.
    Cancel {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// Reason for cancellation.
        reason: String,
    },

    /// Generic error notification.
    Error {
        /// Detailed technical error description.
        message: String,
    },
}
