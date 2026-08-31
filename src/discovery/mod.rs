//! Peer discovery via UDP beacon broadcasting and registry management.

pub mod beacon;
pub mod registry;

pub use beacon::{DiscoveryBeacon, DiscoveryService};
pub use registry::{PeerInfo, PeerRegistry};
