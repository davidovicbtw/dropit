//! Local network peer registry with heartbeat and TTL expiration tracking.

use crate::discovery::beacon::DiscoveryBeacon;
use crate::identity::DeviceId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

/// Information about a discovered peer on the local network.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    /// Unique persistent device ID.
    pub device_id: DeviceId,

    /// Human-readable display name.
    pub display_name: String,

    /// OS / platform identifier.
    pub platform: String,

    /// Target network address for TCP transfers.
    pub address: SocketAddr,

    /// Supported protocol capabilities.
    pub capabilities: Vec<String>,

    /// Monotonic timestamp of the latest beacon received.
    #[serde(skip, default = "Instant::now")]
    pub last_seen: Instant,
}

/// In-memory thread-safe registry of active LAN peers.
#[derive(Debug, Clone, Default)]
pub struct PeerRegistry {
    peers: Arc<RwLock<HashMap<DeviceId, PeerInfo>>>,
}

impl PeerRegistry {
    /// Creates a new empty peer registry.
    pub fn new() -> Self {
        Self {
            peers: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Registers or refreshes a peer from an incoming discovery beacon.
    /// Returns `(is_new_peer, peer_info)`.
    pub async fn update_peer(
        &self,
        beacon: DiscoveryBeacon,
        transfer_addr: SocketAddr,
    ) -> (bool, PeerInfo) {
        let mut map = self.peers.write().await;
        let is_new = !map.contains_key(&beacon.device_id);

        let peer = PeerInfo {
            device_id: beacon.device_id,
            display_name: beacon.display_name,
            platform: beacon.platform,
            address: transfer_addr,
            capabilities: beacon.capabilities,
            last_seen: Instant::now(),
        };

        map.insert(beacon.device_id, peer.clone());
        (is_new, peer)
    }

    /// Returns a list of all currently active peers.
    pub async fn list_peers(&self) -> Vec<PeerInfo> {
        let map = self.peers.read().await;
        map.values().cloned().collect()
    }

    /// Finds a peer by full/prefix device ID or case-insensitive display name.
    pub async fn find_peer(&self, query: &str) -> Option<PeerInfo> {
        let map = self.peers.read().await;
        let query_lower = query.to_lowercase();

        // 1. Direct device ID match
        if let Ok(id) = DeviceId::parse(query) {
            if let Some(peer) = map.get(&id) {
                return Some(peer.clone());
            }
        }

        // 2. Prefix or display name match
        for peer in map.values() {
            if peer.device_id.to_string().starts_with(&query_lower)
                || peer.display_name.to_lowercase() == query_lower
            {
                return Some(peer.clone());
            }
        }

        None
    }

    /// Removes peers that haven't sent a beacon within the specified TTL duration.
    pub async fn prune_stale_peers(&self, ttl: Duration) -> Vec<DeviceId> {
        let mut map = self.peers.write().await;
        let now = Instant::now();
        let mut removed = Vec::new();

        map.retain(|id, peer| {
            if now.duration_since(peer.last_seen) > ttl {
                removed.push(*id);
                false
            } else {
                true
            }
        });

        removed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_peer_registry_operations() {
        let registry = PeerRegistry::new();
        let id = DeviceId::generate();
        let addr = "192.168.1.50:52415".parse().unwrap();

        let beacon =
            DiscoveryBeacon::new(id, "Test Laptop".to_string(), "linux".to_string(), 52415);

        let (is_new, peer) = registry.update_peer(beacon, addr).await;
        assert!(is_new);
        assert_eq!(peer.display_name, "Test Laptop");

        let found = registry.find_peer("Test Laptop").await;
        assert!(found.is_some());
        assert_eq!(found.unwrap().device_id, id);

        let found_id = registry.find_peer(&id.to_string()).await;
        assert!(found_id.is_some());

        // Pruning should remove stale peers
        let pruned = registry.prune_stale_peers(Duration::from_millis(0)).await;
        assert_eq!(pruned.len(), 1);
        assert!(registry.list_peers().await.is_empty());
    }
}
