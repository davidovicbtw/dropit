//! Transfer session data structure tracking active file transfers.

use crate::identity::DeviceId;
use crate::protocol::messages::{FileMetadata, TransferId};
use crate::transfer::progress::ProgressTracker;
use crate::transfer::state::TransferState;

/// Maintains state, metadata, and progress for an active or completed transfer session.
#[derive(Debug)]
pub struct TransferSession {
    /// Unique identifier for this transfer.
    pub id: TransferId,

    /// Persistent ID of the remote peer.
    pub peer_id: DeviceId,

    /// Display name of the remote peer.
    pub peer_name: String,

    /// Whether this node is the sender (`true`) or receiver (`false`).
    pub is_outgoing: bool,

    /// List of all files participating in this transfer.
    pub files: Vec<FileMetadata>,

    /// Current lifecycle state.
    pub state: TransferState,

    /// Active progress tracker.
    pub progress: ProgressTracker,
}

impl TransferSession {
    /// Creates a new transfer session.
    pub fn new(
        id: TransferId,
        peer_id: DeviceId,
        peer_name: String,
        is_outgoing: bool,
        files: Vec<FileMetadata>,
    ) -> Self {
        let total_bytes: u64 = files.iter().map(|f| f.size).sum();
        Self {
            id,
            peer_id,
            peer_name,
            is_outgoing,
            files,
            state: TransferState::Negotiating,
            progress: ProgressTracker::new(total_bytes),
        }
    }

    /// Updates the session's lifecycle state.
    pub fn set_state(&mut self, state: TransferState) {
        self.state = state;
    }
}
