//! Engine events emitted to UI and CLI consumers.

use crate::discovery::PeerInfo;
use crate::identity::DeviceId;
use crate::protocol::messages::{FileMetadata, TransferId};
use crate::transfer::ProgressSnapshot;
use serde::{Deserialize, Serialize};

/// High-level events emitted asynchronously by the Dropit engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EngineEvent {
    /// A new peer was discovered on the local network.
    PeerDiscovered(PeerInfo),

    /// A previously discovered peer timed out or went offline.
    PeerLost(DeviceId),

    /// An incoming file transfer request from a remote peer requiring acceptance or rejection.
    IncomingRequest {
        /// Transfer session identifier.
        transfer_id: TransferId,
        /// Information about the sending peer.
        peer_name: String,
        /// Remote peer ID.
        peer_id: DeviceId,
        /// List of files offered.
        files: Vec<FileMetadata>,
        /// Combined size of all files.
        total_bytes: u64,
    },

    /// A transfer session has officially started.
    TransferStarted {
        /// Transfer session identifier.
        transfer_id: TransferId,
        /// Name of the remote peer.
        peer_name: String,
        /// Total bytes in the transfer.
        total_bytes: u64,
        /// Total number of files.
        total_files: usize,
        /// `true` if sending, `false` if receiving.
        is_outgoing: bool,
    },

    /// Progress update during active file streaming.
    TransferProgress {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// Snapshot of progress statistics.
        snapshot: ProgressSnapshot,
    },

    /// A single file in a batch completed streaming and passed integrity verification.
    FileCompleted {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// Relative path of the verified file.
        relative_path: String,
        /// File index identifier.
        file_id: u32,
    },

    /// The entire transfer batch has completed successfully.
    TransferCompleted {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// Summary message.
        message: String,
    },

    /// Transfer was cancelled by either side.
    TransferCancelled {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// Cancellation reason.
        reason: String,
    },

    /// Transfer failed due to an unrecoverable error.
    TransferFailed {
        /// Active transfer ID.
        transfer_id: TransferId,
        /// Error description.
        error: String,
    },
}
