//! Transfer state machine representing the lifecycle of an end-to-end transfer session.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Strongly typed states for a peer file transfer session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferState {
    /// Peer has been discovered and initial connection is being established.
    Discovered,

    /// Handshake and capability negotiation in progress.
    Negotiating,

    /// Transfer request sent/received, waiting for explicit user approval.
    WaitingForApproval,

    /// Transfer was accepted by the recipient; preparing buffers and files.
    Accepted,

    /// Calculating checksums or opening destination files.
    Preparing,

    /// Active streaming of file chunks over the network.
    Transferring {
        /// 1-based index of current file being streamed.
        current_file_index: usize,
        /// Total number of files in the batch.
        total_files: usize,
    },

    /// Actively paused by either peer.
    Paused,

    /// Stream completed; validating SHA-256 integrity checksums.
    Verifying,

    /// Transfer successfully completed and all files committed.
    Completed,

    /// Transfer was explicitly cancelled or rejected.
    Cancelled {
        /// Reason for cancellation.
        reason: String,
    },

    /// Transfer failed due to network, filesystem, or integrity error.
    Failed {
        /// Error explanation.
        error: String,
    },
}

impl TransferState {
    /// Returns `true` if the state represents an active, ongoing transfer.
    pub fn is_active(&self) -> bool {
        matches!(
            self,
            Self::Discovered
                | Self::Negotiating
                | Self::WaitingForApproval
                | Self::Accepted
                | Self::Preparing
                | Self::Transferring { .. }
                | Self::Paused
                | Self::Verifying
        )
    }

    /// Returns `true` if the transfer has reached a terminal state.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Cancelled { .. } | Self::Failed { .. }
        )
    }
}

impl fmt::Display for TransferState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Discovered => write!(f, "Discovered"),
            Self::Negotiating => write!(f, "Negotiating"),
            Self::WaitingForApproval => write!(f, "Waiting for Approval"),
            Self::Accepted => write!(f, "Accepted"),
            Self::Preparing => write!(f, "Preparing"),
            Self::Transferring {
                current_file_index,
                total_files,
            } => {
                write!(f, "Transferring ({current_file_index}/{total_files})")
            }
            Self::Paused => write!(f, "Paused"),
            Self::Verifying => write!(f, "Verifying Integrity"),
            Self::Completed => write!(f, "Completed"),
            Self::Cancelled { reason } => write!(f, "Cancelled ({reason})"),
            Self::Failed { error } => write!(f, "Failed ({error})"),
        }
    }
}
