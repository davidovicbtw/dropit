//! Command line interface definition and execution handlers.

use crate::config::DropitConfig;
use crate::engine::{DropitEngine, EngineEvent};
use crate::error::{DropitError, Result};
use crate::identity::DeviceIdentity;
use crate::transfer::ProgressTracker;
use clap::{Parser, Subcommand};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

/// Dropit: Fast, private peer-to-peer file transfers over your local network.
#[derive(Debug, Parser)]
#[command(name = "dropit", version, about, long_about = None)]
pub struct Cli {
    /// Custom path to config file.
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// Subcommand to execute.
    #[command(subcommand)]
    pub command: Commands,
}

/// Dropit subcommands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// List nearby Dropit peers discovered on the local network.
    Devices {
        /// Discovery duration in seconds before listing.
        #[arg(short, long, default_value_t = 3)]
        timeout: u64,
    },

    /// Send one or more files to a remote peer.
    Send {
        /// Path to the file or directory to send.
        file: PathBuf,

        /// Peer name or Device ID to send to.
        peer: String,
    },

    /// Start in receive daemon mode waiting for incoming transfer requests.
    Receive {
        /// Destination directory to save incoming files.
        #[arg(short, long)]
        save_dir: Option<PathBuf>,

        /// Automatically accept incoming transfers without manual confirmation.
        #[arg(short, long)]
        auto_accept: bool,
    },

    /// Display local device identity and engine status.
    Status,
}

impl Cli {
    /// Executes the CLI command.
    pub async fn run(self) -> Result<()> {
        let mut config = DropitConfig::default();
        let identity_file = DeviceIdentity::identity_file_path()?;
        let identity = DeviceIdentity::load_or_create(&identity_file, None).await?;

        match self.command {
            Commands::Status => {
                println!("\nDropit Device Status");
                println!("====================");
                println!("Device ID:    {}", identity.id);
                println!("Display Name: {}", identity.display_name);
                println!("Platform:     {}", identity.platform);
                println!("Downloads:    {}", config.download_dir.display());
                println!("TCP Port:     {}", config.transfer_port);
                println!("UDP Port:     {}\n", config.discovery_port);
                Ok(())
            }

            Commands::Devices { timeout } => {
                let engine = DropitEngine::new(identity, config);
                engine.start().await?;

                println!(
                    "Scanning local network for Dropit peers (waiting {}s)...",
                    timeout
                );
                tokio::time::sleep(Duration::from_secs(timeout)).await;

                let peers = engine.registry().list_peers().await;
                println!("\nDiscovered Devices ({})", peers.len());
                println!("============================================================");
                if peers.is_empty() {
                    println!("No other Dropit peers found on this network.");
                } else {
                    for peer in peers {
                        println!(
                            "• {} [{}] - Address: {}",
                            peer.display_name, peer.platform, peer.address
                        );
                        println!("  ID: {}", peer.device_id);
                    }
                }
                println!();
                Ok(())
            }

            Commands::Send { file, peer } => {
                let engine = DropitEngine::new(identity, config);
                engine.start().await?;

                println!("Resolving peer '{}'...", peer);
                let mut found_peer = None;
                for _ in 0..10 {
                    if let Some(p) = engine.registry().find_peer(&peer).await {
                        found_peer = Some(p);
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }

                let target_peer = match found_peer {
                    Some(p) => p,
                    None => {
                        return Err(DropitError::PeerNotFound(format!(
                            "Peer '{peer}' could not be located on the local network"
                        )));
                    }
                };

                println!(
                    "Connecting to {} ({}) ...",
                    target_peer.display_name, target_peer.address
                );

                let mut event_rx = engine.subscribe();
                let transfer_handle = tokio::spawn({
                    let file_path = file.clone();
                    let target = target_peer.clone();
                    async move { engine.send_files(&target, &[file_path]).await }
                });

                while let Ok(event) = event_rx.recv().await {
                    match event {
                        EngineEvent::TransferStarted {
                            total_bytes,
                            total_files,
                            ..
                        } => {
                            println!(
                                "\nSending {} files ({}) to {}",
                                total_files,
                                ProgressTracker::format_bytes(total_bytes),
                                target_peer.display_name
                            );
                        }
                        EngineEvent::TransferProgress { snapshot, .. } => {
                            let speed = ProgressTracker::format_speed(snapshot.speed_bytes_per_sec);
                            let transferred =
                                ProgressTracker::format_bytes(snapshot.bytes_transferred);
                            let total = ProgressTracker::format_bytes(snapshot.total_bytes);
                            let eta = snapshot
                                .eta_seconds
                                .map(|s| format!("ETA {s}s"))
                                .unwrap_or_else(|| "calculating...".to_string());

                            print!(
                                "\rProgress: [{:.1}%] {} / {} ({}, {})    ",
                                snapshot.percentage, transferred, total, speed, eta
                            );
                            let _ = io::stdout().flush();
                        }
                        EngineEvent::FileCompleted { relative_path, .. } => {
                            println!("\n✓ File transferred: {relative_path}");
                        }
                        EngineEvent::TransferCompleted { message, .. } => {
                            println!("\nTransfer Complete: {message}");
                            break;
                        }
                        EngineEvent::TransferCancelled { reason, .. } => {
                            println!("\nTransfer Cancelled: {reason}");
                            break;
                        }
                        EngineEvent::TransferFailed { error, .. } => {
                            println!("\nTransfer Failed: {error}");
                            break;
                        }
                        _ => {}
                    }
                }

                match transfer_handle.await {
                    Ok(Ok(_)) => Ok(()),
                    Ok(Err(e)) => Err(e),
                    Err(e) => Err(DropitError::Internal(e.to_string())),
                }
            }

            Commands::Receive {
                save_dir,
                auto_accept,
            } => {
                if let Some(dir) = save_dir {
                    config.download_dir = dir;
                }
                config.auto_accept = auto_accept;

                let engine = Arc::new(DropitEngine::new(identity.clone(), config.clone()));
                engine.start().await?;

                println!("\nDropit Receiver Online");
                println!("======================");
                println!("Device Name: {}", identity.display_name);
                println!("Saving to:   {}", config.download_dir.display());
                println!("Auto-Accept: {}", config.auto_accept);
                println!("\nWaiting for incoming transfers... (Press Ctrl+C to stop)\n");

                let mut event_rx = engine.subscribe();
                let engine_ref = Arc::clone(&engine);

                while let Ok(event) = event_rx.recv().await {
                    match event {
                        EngineEvent::IncomingRequest {
                            transfer_id,
                            peer_name,
                            total_bytes,
                            files,
                            ..
                        } => {
                            println!("\n--- Incoming Transfer Request ---");
                            println!("From:  {}", peer_name);
                            println!(
                                "Files: {} ({})",
                                files.len(),
                                ProgressTracker::format_bytes(total_bytes)
                            );
                            for f in &files {
                                println!(
                                    " • {} ({})",
                                    f.relative_path,
                                    ProgressTracker::format_bytes(f.size)
                                );
                            }
                            print!("Accept this transfer? [Y/n]: ");
                            let _ = io::stdout().flush();

                            let mut input = String::new();
                            let _ = io::stdin().read_line(&mut input);
                            let accept = !input.trim().eq_ignore_ascii_case("n");
                            let _ = engine_ref.respond_transfer(transfer_id, accept).await;
                        }
                        EngineEvent::TransferStarted {
                            peer_name,
                            total_bytes,
                            ..
                        } => {
                            println!(
                                "Receiving transfer from {} ({})...",
                                peer_name,
                                ProgressTracker::format_bytes(total_bytes)
                            );
                        }
                        EngineEvent::TransferProgress { snapshot, .. } => {
                            let speed = ProgressTracker::format_speed(snapshot.speed_bytes_per_sec);
                            let transferred =
                                ProgressTracker::format_bytes(snapshot.bytes_transferred);
                            let total = ProgressTracker::format_bytes(snapshot.total_bytes);
                            print!(
                                "\rDownloading: [{:.1}%] {} / {} ({})    ",
                                snapshot.percentage, transferred, total, speed
                            );
                            let _ = io::stdout().flush();
                        }
                        EngineEvent::FileCompleted { relative_path, .. } => {
                            println!("\n✓ File verified & saved: {relative_path}");
                        }
                        EngineEvent::TransferCompleted { message, .. } => {
                            println!("\n✓ Transfer finished: {message}\n");
                        }
                        _ => {}
                    }
                }

                Ok(())
            }
        }
    }
}
