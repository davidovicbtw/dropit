//! High-level engine orchestrating discovery, socket servers, and file transfer sessions.

pub mod events;
pub mod orchestrator;

pub use events::EngineEvent;
pub use orchestrator::DropitEngine;
