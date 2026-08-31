//! # Dropit
//!
//! **Dropit** is an open-source, high-performance, private peer-to-peer local-network
//! file transfer library and application.
//!
//! ## Architecture
//!
//! ```text
//! UI / CLI Layer
//!    ↓
//! Application Engine (Orchestrator)
//!    ↓
//! Transfer Domain (State Machine & Sessions)
//!    ↓
//! Protocol Layer (Length-prefixed Framing & Messages)
//!    ↓
//! Networking (Async TCP Streams & UDP Discovery)
//!    ↓
//! Filesystem / OS (Path Sanitization, Chunked Streaming & Atomic Writes)
//! ```
//!
//! ## Key Modules
//! - [`identity`]: Persistent device identity management.
//! - [`discovery`]: UDP broadcast beaconing and active peer tracking.
//! - [`protocol`]: Strongly typed wire protocol framing and codecs.
//! - [`filesystem`]: Safe path sandboxing, streaming chunk readers, and atomic file writers with SHA-256 validation.
//! - [`transfer`]: Transfer states, progress tracking, and session data structures.
//! - [`engine`]: Background runtime orchestrating discovery, TCP listeners, and outbound transfers.
//! - [`cli`]: Command-line interface subcommands.

pub mod cli;
pub mod config;
pub mod discovery;
pub mod engine;
pub mod error;
pub mod filesystem;
pub mod identity;
pub mod protocol;
pub mod transfer;

pub use config::DropitConfig;
pub use engine::{DropitEngine, EngineEvent};
pub use error::{DropitError, Result};
pub use identity::{DeviceId, DeviceIdentity};
pub use protocol::{FileMetadata, ProtocolMessage, TransferId};
pub use transfer::{ProgressSnapshot, ProgressTracker, TransferState};
