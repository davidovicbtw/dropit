//! UDP beacon message and broadcaster/listener implementation for local LAN discovery.

use crate::error::{DropitError, Result};
use crate::identity::DeviceId;
use crate::protocol::PROTOCOL_VERSION;
use serde::{Deserialize, Serialize};
use socket2::{Domain, Protocol, Socket, Type};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UdpSocket;
use tokio::sync::broadcast;
use tracing::debug;

/// Structured discovery beacon payload broadcasted across local network interfaces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryBeacon {
    /// Wire protocol version supported.
    pub protocol_version: u32,

    /// Unique persistent device identifier.
    pub device_id: DeviceId,

    /// Human-friendly display name.
    pub display_name: String,

    /// Operating system / platform identifier.
    pub platform: String,

    /// TCP port on which this peer accepts incoming file transfer connections.
    pub transfer_port: u16,

    /// Supported feature capabilities (e.g. ["streaming", "pause_resume"]).
    pub capabilities: Vec<String>,
}

impl DiscoveryBeacon {
    /// Creates a new discovery beacon for the local device.
    pub fn new(
        device_id: DeviceId,
        display_name: String,
        platform: String,
        transfer_port: u16,
    ) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            device_id,
            display_name,
            platform,
            transfer_port,
            capabilities: vec!["streaming".to_string(), "sha256_verify".to_string()],
        }
    }
}

/// Service that broadcasts local presence and listens for remote peer announcements.
pub struct DiscoveryService {
    beacon: DiscoveryBeacon,
    discovery_port: u16,
}

impl DiscoveryService {
    /// Creates a new discovery service instance.
    pub fn new(beacon: DiscoveryBeacon, discovery_port: u16) -> Self {
        Self {
            beacon,
            discovery_port,
        }
    }

    /// Starts the background UDP broadcast and listener tasks.
    pub async fn start(
        &self,
        peer_tx: broadcast::Sender<(DiscoveryBeacon, SocketAddr)>,
    ) -> Result<()> {
        let socket = self.create_reusable_socket(self.discovery_port)?;
        let udp_socket = Arc::new(UdpSocket::from_std(socket.into())?);

        // Spawn UDP Listener
        let listener_socket = Arc::clone(&udp_socket);
        let my_id = self.beacon.device_id;
        tokio::spawn(async move {
            let mut buf = vec![0u8; 2048];
            loop {
                match listener_socket.recv_from(&mut buf).await {
                    Ok((n, src_addr)) => {
                        if let Ok(beacon) = serde_json::from_slice::<DiscoveryBeacon>(&buf[..n]) {
                            // Filter out beacons sent by our own device
                            if beacon.device_id != my_id {
                                let mut transfer_addr = src_addr;
                                transfer_addr.set_port(beacon.transfer_port);
                                let _ = peer_tx.send((beacon, transfer_addr));
                            }
                        }
                    }
                    Err(e) => {
                        debug!("UDP discovery receive error: {e}");
                    }
                }
            }
        });

        // Spawn UDP Broadcaster
        let beacon = self.beacon.clone();
        let broadcast_port = self.discovery_port;
        let broadcaster_socket = Arc::clone(&udp_socket);
        tokio::spawn(async move {
            let broadcast_addr =
                SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::BROADCAST, broadcast_port));
            loop {
                if let Ok(payload) = serde_json::to_vec(&beacon) {
                    if let Err(e) = broadcaster_socket.send_to(&payload, broadcast_addr).await {
                        debug!("Failed to broadcast UDP discovery beacon: {e}");
                    }
                }
                tokio::time::sleep(Duration::from_secs(2)).await;
            }
        });

        Ok(())
    }

    /// Helper to create a cross-platform UDP socket configured for broadcast and port reuse.
    fn create_reusable_socket(&self, port: u16) -> Result<Socket> {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))
            .map_err(|e| DropitError::Discovery(format!("Failed to create UDP socket: {e}")))?;

        socket
            .set_reuse_address(true)
            .map_err(|e| DropitError::Discovery(format!("Failed to set SO_REUSEADDR: {e}")))?;

        socket
            .set_broadcast(true)
            .map_err(|e| DropitError::Discovery(format!("Failed to enable broadcast: {e}")))?;

        socket
            .set_nonblocking(true)
            .map_err(|e| DropitError::Discovery(format!("Failed to set non-blocking: {e}")))?;

        let bind_addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port);
        socket.bind(&bind_addr.into()).map_err(|e| {
            DropitError::Discovery(format!("Failed to bind UDP socket to port {port}: {e}"))
        })?;

        Ok(socket)
    }
}
