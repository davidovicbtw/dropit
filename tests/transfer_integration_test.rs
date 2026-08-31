//! End-to-end integration tests for Dropit transfer engine, integrity verification, and path security.

use dropit::config::DropitConfig;
use dropit::discovery::PeerInfo;
use dropit::engine::DropitEngine;
use dropit::filesystem::PathSanitizer;
use dropit::identity::DeviceIdentity;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;
use tempfile::tempdir;

#[tokio::test]
async fn test_end_to_end_single_and_multi_file_transfer() {
    let receiver_dir = tempdir().expect("receiver tempdir failed");
    let sender_dir = tempdir().expect("sender tempdir failed");

    // Create test files
    let file1_path = sender_dir.path().join("document.pdf");
    let file2_path = sender_dir.path().join("image.png");
    let content1 = b"Sample PDF document data for transfer verification";
    let content2 = b"Sample PNG binary data with various bytes 1234567890";
    tokio::fs::write(&file1_path, content1).await.unwrap();
    tokio::fs::write(&file2_path, content2).await.unwrap();

    // Setup Receiver Engine
    let receiver_identity = DeviceIdentity::new("Receiver Node".to_string());
    let tcp_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let assigned_port = tcp_listener.local_addr().unwrap().port();
    drop(tcp_listener);

    let receiver_config = DropitConfig {
        download_dir: receiver_dir.path().to_path_buf(),
        auto_accept: true,
        transfer_port: assigned_port,
        discovery_port: assigned_port + 1,
        ..Default::default()
    };
    let receiver_engine = DropitEngine::new(receiver_identity.clone(), receiver_config);
    receiver_engine.start().await.unwrap();

    // Setup Sender Engine
    let sender_identity = DeviceIdentity::new("Sender Node".to_string());
    let sender_config = DropitConfig {
        transfer_port: assigned_port + 10,
        discovery_port: assigned_port + 11,
        ..Default::default()
    };
    let sender_engine = DropitEngine::new(sender_identity, sender_config);

    // Target Peer Info
    let target_peer = PeerInfo {
        device_id: receiver_identity.id,
        display_name: receiver_identity.display_name,
        platform: receiver_identity.platform,
        address: SocketAddr::from(([127, 0, 0, 1], assigned_port)),
        capabilities: vec!["streaming".to_string()],
        last_seen: std::time::Instant::now(),
    };

    // Send files
    let transfer_id = sender_engine
        .send_files(&target_peer, &[file1_path.clone(), file2_path.clone()])
        .await
        .expect("Transfer failed");

    assert!(!transfer_id.to_string().is_empty());

    // Give asynchronous filesystem rename a brief moment
    tokio::time::sleep(Duration::from_millis(150)).await;

    // Verify files arrived in receiver directory
    let received1 = receiver_dir.path().join("document.pdf");
    let received2 = receiver_dir.path().join("image.png");

    assert!(tokio::fs::try_exists(&received1).await.unwrap());
    assert!(tokio::fs::try_exists(&received2).await.unwrap());

    assert_eq!(tokio::fs::read(&received1).await.unwrap(), content1);
    assert_eq!(tokio::fs::read(&received2).await.unwrap(), content2);
}

#[tokio::test]
async fn test_transfer_declined_by_receiver() {
    let receiver_dir = tempdir().expect("receiver tempdir failed");
    let sender_dir = tempdir().expect("sender tempdir failed");

    let file_path = sender_dir.path().join("file.txt");
    tokio::fs::write(&file_path, b"declined payload")
        .await
        .unwrap();

    let receiver_identity = DeviceIdentity::new("Declining Node".to_string());
    let tcp_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let assigned_port = tcp_listener.local_addr().unwrap().port();
    drop(tcp_listener);

    let receiver_config = DropitConfig {
        download_dir: receiver_dir.path().to_path_buf(),
        auto_accept: false,
        transfer_port: assigned_port,
        discovery_port: assigned_port + 1,
        ..Default::default()
    };
    let receiver_engine = DropitEngine::new(receiver_identity.clone(), receiver_config);
    receiver_engine.start().await.unwrap();

    // Spawn task to decline incoming transfer
    let mut rx = receiver_engine.subscribe();
    let decliner_handle = receiver_engine.clone();
    tokio::spawn(async move {
        while let Ok(event) = rx.recv().await {
            if let dropit::engine::EngineEvent::IncomingRequest { transfer_id, .. } = event {
                // Reject explicitly
                let _ = decliner_handle.respond_transfer(transfer_id, false).await;
                break;
            }
        }
    });

    let sender_identity = DeviceIdentity::new("Sender".to_string());
    let sender_config = DropitConfig {
        transfer_port: assigned_port + 20,
        discovery_port: assigned_port + 21,
        ..Default::default()
    };
    let sender_engine = DropitEngine::new(sender_identity, sender_config);

    let target_peer = PeerInfo {
        device_id: receiver_identity.id,
        display_name: receiver_identity.display_name,
        platform: receiver_identity.platform,
        address: SocketAddr::from(([127, 0, 0, 1], assigned_port)),
        capabilities: vec!["streaming".to_string()],
        last_seen: std::time::Instant::now(),
    };

    let result = sender_engine.send_files(&target_peer, &[file_path]).await;
    assert!(result.is_err());
    let err_str = result.err().unwrap().to_string();
    assert!(err_str.contains("declined") || err_str.contains("Declined"));
}

#[tokio::test]
async fn test_path_traversal_rejection() {
    let base_dir = PathBuf::from("/safe/downloads");

    let malicious_inputs = vec![
        "../../etc/passwd",
        "/etc/shadow",
        "nested/../../secret",
        "c:\\windows\\system32",
        "foo/\0/bar",
        "",
    ];

    for malicious in malicious_inputs {
        let result = PathSanitizer::sanitize_relative_path(malicious, &base_dir);
        assert!(result.is_err(), "Expected '{malicious}' to be rejected");
    }
}
