//! Core engine orchestrating local network discovery, incoming TCP listener, and outbound transfers.

use crate::config::DropitConfig;
use crate::discovery::{DiscoveryBeacon, DiscoveryService, PeerInfo, PeerRegistry};
use crate::engine::events::EngineEvent;
use crate::error::{DropitError, Result};
use crate::filesystem::{FileReader, FileWriter, PathSanitizer};
use crate::identity::DeviceIdentity;
use crate::protocol::{ProtocolCodec, ProtocolMessage, TransferId, PROTOCOL_VERSION};
use crate::transfer::ProgressTracker;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::fs::File;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, oneshot, RwLock};
use tokio_util::codec::Framed;
use tracing::{error, info, warn};

/// Orchestrates the entire Dropit background runtime.
#[derive(Clone)]
pub struct DropitEngine {
    identity: Arc<DeviceIdentity>,
    config: Arc<DropitConfig>,
    registry: PeerRegistry,
    event_tx: broadcast::Sender<EngineEvent>,
    pending_approvals: Arc<RwLock<HashMap<TransferId, oneshot::Sender<bool>>>>,
}

impl DropitEngine {
    /// Creates a new Dropit engine instance.
    pub fn new(identity: DeviceIdentity, config: DropitConfig) -> Self {
        let (event_tx, _) = broadcast::channel(128);
        Self {
            identity: Arc::new(identity),
            config: Arc::new(config),
            registry: PeerRegistry::new(),
            event_tx,
            pending_approvals: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Returns a broadcast receiver for consuming engine events.
    pub fn subscribe(&self) -> broadcast::Receiver<EngineEvent> {
        self.event_tx.subscribe()
    }

    /// Accesses the local device identity.
    pub fn identity(&self) -> &DeviceIdentity {
        &self.identity
    }

    /// Accesses the current peer registry.
    pub fn registry(&self) -> &PeerRegistry {
        &self.registry
    }

    /// Responds to an incoming transfer request with user acceptance or decline.
    pub async fn respond_transfer(&self, transfer_id: TransferId, accept: bool) -> Result<()> {
        let mut map = self.pending_approvals.write().await;
        if let Some(sender) = map.remove(&transfer_id) {
            let _ = sender.send(accept);
            Ok(())
        } else {
            Err(DropitError::Internal(format!(
                "No pending transfer approval found for ID {transfer_id}"
            )))
        }
    }

    /// Starts the engine: launches discovery beaconing, peer expiration, and TCP listener.
    pub async fn start(&self) -> Result<()> {
        let tcp_listener = TcpListener::bind(("0.0.0.0", self.config.transfer_port)).await?;
        let bound_port = tcp_listener.local_addr()?.port();

        // 1. Start UDP Discovery
        let beacon = DiscoveryBeacon::new(
            self.identity.id,
            self.identity.display_name.clone(),
            self.identity.platform.clone(),
            bound_port,
        );
        let discovery = DiscoveryService::new(beacon, self.config.discovery_port);
        let (beacon_tx, mut beacon_rx) = broadcast::channel(64);
        discovery.start(beacon_tx).await?;

        // 2. Spawn Beacon processing loop
        let registry = self.registry.clone();
        let event_tx = self.event_tx.clone();
        tokio::spawn(async move {
            while let Ok((beacon, addr)) = beacon_rx.recv().await {
                let (is_new, peer_info) = registry.update_peer(beacon, addr).await;
                if is_new {
                    let _ = event_tx.send(EngineEvent::PeerDiscovered(peer_info));
                }
            }
        });

        // 3. Spawn Peer TTL Pruning loop
        let prune_registry = self.registry.clone();
        let prune_tx = self.event_tx.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(4)).await;
                let pruned = prune_registry
                    .prune_stale_peers(Duration::from_secs(8))
                    .await;
                for peer_id in pruned {
                    let _ = prune_tx.send(EngineEvent::PeerLost(peer_id));
                }
            }
        });

        // 4. Spawn TCP Accept loop
        let engine_identity = Arc::clone(&self.identity);
        let engine_config = Arc::clone(&self.config);
        let engine_events = self.event_tx.clone();
        let engine_approvals = Arc::clone(&self.pending_approvals);

        tokio::spawn(async move {
            loop {
                match tcp_listener.accept().await {
                    Ok((socket, peer_addr)) => {
                        let identity = Arc::clone(&engine_identity);
                        let config = Arc::clone(&engine_config);
                        let events = engine_events.clone();
                        let approvals = Arc::clone(&engine_approvals);

                        tokio::spawn(async move {
                            if let Err(e) = Self::handle_incoming_connection(
                                socket, peer_addr, identity, config, events, approvals,
                            )
                            .await
                            {
                                warn!("Error handling incoming transfer from {peer_addr}: {e}");
                            }
                        });
                    }
                    Err(e) => {
                        error!("TCP accept error: {e}");
                        break;
                    }
                }
            }
        });

        info!(
            "Dropit Engine started for '{}' on port {}",
            self.identity.display_name, bound_port
        );
        Ok(())
    }

    /// Handles an incoming TCP connection from a remote peer.
    async fn handle_incoming_connection(
        socket: TcpStream,
        _peer_addr: SocketAddr,
        _identity: Arc<DeviceIdentity>,
        config: Arc<DropitConfig>,
        events: broadcast::Sender<EngineEvent>,
        approvals: Arc<RwLock<HashMap<TransferId, oneshot::Sender<bool>>>>,
    ) -> Result<()> {
        let mut framed = Framed::new(socket, ProtocolCodec);

        // 1. Handshake
        let hello = match framed.next().await {
            Some(Ok(ProtocolMessage::Hello {
                protocol_version,
                sender_id,
                display_name,
            })) => {
                if protocol_version != PROTOCOL_VERSION {
                    let msg = ProtocolMessage::HelloAck {
                        accepted: false,
                        message: Some(format!("Unsupported protocol version: {protocol_version}")),
                    };
                    let _ = framed.send(msg).await;
                    return Err(DropitError::Protocol(format!(
                        "Incompatible protocol version {protocol_version}"
                    )));
                }
                framed
                    .send(ProtocolMessage::HelloAck {
                        accepted: true,
                        message: None,
                    })
                    .await?;
                (sender_id, display_name)
            }
            _ => {
                return Err(DropitError::Protocol(
                    "Expected Hello handshake frame".to_string(),
                ));
            }
        };

        let (sender_id, sender_name) = hello;

        // 2. Transfer Request
        let (transfer_id, total_bytes, files) = match framed.next().await {
            Some(Ok(ProtocolMessage::TransferRequest {
                transfer_id,
                total_bytes,
                files,
                ..
            })) => (transfer_id, total_bytes, files),
            _ => {
                return Err(DropitError::Protocol(
                    "Expected TransferRequest frame".to_string(),
                ));
            }
        };

        // 3. User Approval / Auto Accept
        let accepted = if config.auto_accept {
            true
        } else {
            let (approval_tx, approval_rx) = oneshot::channel();
            {
                let mut map = approvals.write().await;
                map.insert(transfer_id, approval_tx);
            }

            let _ = events.send(EngineEvent::IncomingRequest {
                transfer_id,
                peer_name: sender_name.clone(),
                peer_id: sender_id,
                files: files.clone(),
                total_bytes,
            });

            approval_rx.await.unwrap_or_default()
        };

        if !accepted {
            framed
                .send(ProtocolMessage::TransferResponse {
                    transfer_id,
                    accepted: false,
                    reason: Some("Transfer was declined by recipient".to_string()),
                })
                .await?;
            return Ok(());
        }

        framed
            .send(ProtocolMessage::TransferResponse {
                transfer_id,
                accepted: true,
                reason: None,
            })
            .await?;

        let _ = events.send(EngineEvent::TransferStarted {
            transfer_id,
            peer_name: sender_name.clone(),
            total_bytes,
            total_files: files.len(),
            is_outgoing: false,
        });

        // 4. Stream and write each file
        let mut progress = ProgressTracker::new(total_bytes);

        for expected_file in &files {
            match framed.next().await {
                Some(Ok(ProtocolMessage::FileStart { file_id, .. }))
                    if file_id == expected_file.file_id => {}
                _ => {
                    return Err(DropitError::Protocol(format!(
                        "Expected FileStart for file_id {}",
                        expected_file.file_id
                    )));
                }
            }

            let dest_path = PathSanitizer::sanitize_relative_path(
                &expected_file.relative_path,
                &config.download_dir,
            )?;
            let mut writer =
                FileWriter::create(dest_path, expected_file.size, expected_file.sha256.clone())
                    .await?;

            loop {
                match framed.next().await {
                    Some(Ok(ProtocolMessage::DataChunk {
                        file_id,
                        offset,
                        data_base64,
                        ..
                    })) if file_id == expected_file.file_id => {
                        let chunk = BASE64.decode(data_base64).map_err(|e| {
                            DropitError::Protocol(format!("Invalid base64 payload: {e}"))
                        })?;
                        let chunk_len = chunk.len();
                        writer.write_chunk(offset, &chunk).await?;
                        progress.advance(chunk_len);
                        let _ = events.send(EngineEvent::TransferProgress {
                            transfer_id,
                            snapshot: progress.snapshot(),
                        });
                    }
                    Some(Ok(ProtocolMessage::FileEnd {
                        file_id, sha256, ..
                    })) if file_id == expected_file.file_id => {
                        if !sha256.eq_ignore_ascii_case(&expected_file.sha256) {
                            writer.abort().await?;
                            return Err(DropitError::IntegrityMismatch {
                                file: expected_file.relative_path.clone(),
                                expected: expected_file.sha256.clone(),
                                actual: sha256,
                            });
                        }
                        writer.commit().await?;
                        let _ = events.send(EngineEvent::FileCompleted {
                            transfer_id,
                            relative_path: expected_file.relative_path.clone(),
                            file_id: expected_file.file_id,
                        });
                        break;
                    }
                    Some(Ok(ProtocolMessage::Cancel { reason, .. })) => {
                        writer.abort().await?;
                        let _ = events.send(EngineEvent::TransferCancelled {
                            transfer_id,
                            reason,
                        });
                        return Ok(());
                    }
                    _ => {
                        writer.abort().await?;
                        return Err(DropitError::Protocol(
                            "Unexpected message during file streaming".to_string(),
                        ));
                    }
                }
            }
        }

        // 5. Transfer Complete
        match framed.next().await {
            Some(Ok(ProtocolMessage::TransferComplete { .. })) => {
                let _ = events.send(EngineEvent::TransferCompleted {
                    transfer_id,
                    message: format!("Successfully received {} files", files.len()),
                });
            }
            _ => {
                warn!("TransferComplete frame missing or invalid");
            }
        }

        Ok(())
    }

    /// Sends a list of files to a remote peer.
    pub async fn send_files(&self, peer: &PeerInfo, file_paths: &[PathBuf]) -> Result<TransferId> {
        let files_to_send = FileReader::collect_files(file_paths).await?;
        if files_to_send.is_empty() {
            return Err(DropitError::Filesystem {
                path: PathBuf::from("."),
                reason: "No valid files found to transfer".to_string(),
            });
        }

        let mut metadata_list = Vec::new();
        for (idx, (abs_path, rel_path)) in files_to_send.iter().enumerate() {
            let meta = FileReader::prepare_file((idx + 1) as u32, abs_path, Some(rel_path.clone()))
                .await?;
            metadata_list.push(meta);
        }

        let total_bytes: u64 = metadata_list.iter().map(|f| f.size).sum();
        let transfer_id = TransferId::generate();

        let socket = TcpStream::connect(peer.address).await?;
        let mut framed = Framed::new(socket, ProtocolCodec);

        // 1. Handshake
        framed
            .send(ProtocolMessage::Hello {
                protocol_version: PROTOCOL_VERSION,
                sender_id: self.identity.id,
                display_name: self.identity.display_name.clone(),
            })
            .await?;

        match framed.next().await {
            Some(Ok(ProtocolMessage::HelloAck { accepted: true, .. })) => {}
            Some(Ok(ProtocolMessage::HelloAck {
                accepted: false,
                message,
            })) => {
                return Err(DropitError::Protocol(format!(
                    "Peer rejected handshake: {}",
                    message.unwrap_or_default()
                )));
            }
            _ => {
                return Err(DropitError::Protocol("Handshake failed".to_string()));
            }
        }

        // 2. Transfer Request
        framed
            .send(ProtocolMessage::TransferRequest {
                transfer_id,
                sender_id: self.identity.id,
                sender_name: self.identity.display_name.clone(),
                total_bytes,
                files: metadata_list.clone(),
            })
            .await?;

        // 3. Await Approval
        match framed.next().await {
            Some(Ok(ProtocolMessage::TransferResponse { accepted: true, .. })) => {}
            Some(Ok(ProtocolMessage::TransferResponse {
                accepted: false,
                reason,
                ..
            })) => {
                return Err(DropitError::TransferDeclined {
                    peer_id: peer.device_id.to_string(),
                    reason: reason.unwrap_or_else(|| "Declined by recipient".to_string()),
                });
            }
            _ => {
                return Err(DropitError::Protocol(
                    "Unexpected response to TransferRequest".to_string(),
                ));
            }
        }

        let _ = self.event_tx.send(EngineEvent::TransferStarted {
            transfer_id,
            peer_name: peer.display_name.clone(),
            total_bytes,
            total_files: metadata_list.len(),
            is_outgoing: true,
        });

        // 4. Stream file chunks
        let mut progress = ProgressTracker::new(total_bytes);
        let chunk_size = self.config.chunk_size;

        for (meta, (abs_path, _)) in metadata_list.iter().zip(files_to_send.iter()) {
            framed
                .send(ProtocolMessage::FileStart {
                    transfer_id,
                    file_id: meta.file_id,
                })
                .await?;

            let mut file = File::open(abs_path).await?;
            let mut buffer = vec![0u8; chunk_size];
            let mut offset = 0u64;

            loop {
                let n = file.read(&mut buffer).await?;
                if n == 0 {
                    break;
                }

                let chunk_data = BASE64.encode(&buffer[..n]);
                framed
                    .send(ProtocolMessage::DataChunk {
                        transfer_id,
                        file_id: meta.file_id,
                        offset,
                        data_base64: chunk_data,
                    })
                    .await?;

                offset += n as u64;
                progress.advance(n);

                let _ = self.event_tx.send(EngineEvent::TransferProgress {
                    transfer_id,
                    snapshot: progress.snapshot(),
                });
            }

            framed
                .send(ProtocolMessage::FileEnd {
                    transfer_id,
                    file_id: meta.file_id,
                    sha256: meta.sha256.clone(),
                })
                .await?;

            let _ = self.event_tx.send(EngineEvent::FileCompleted {
                transfer_id,
                relative_path: meta.relative_path.clone(),
                file_id: meta.file_id,
            });
        }

        // 5. Complete
        framed
            .send(ProtocolMessage::TransferComplete {
                transfer_id,
                success: true,
                message: Some("Transfer completed".to_string()),
            })
            .await?;

        let _ = self.event_tx.send(EngineEvent::TransferCompleted {
            transfer_id,
            message: format!("Transferred {} files successfully", metadata_list.len()),
        });

        Ok(transfer_id)
    }
}
