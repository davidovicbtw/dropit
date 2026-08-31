# Product Context: Dropit

## Problem Statement
Users frequently need to move files between nearby computers, workstations, laptops, or test benches on a local network. Existing solutions often suffer from:
- Reliance on external cloud storage (Dropbox, Google Drive) which leaks private data and wastes internet bandwidth.
- Complex configuration or setup (SMB/NFS shares, SSH/SCP with keys and IP configurations).
- Fragile ad-hoc scripts with no transfer approval, path sanitization, or cryptographic integrity verification.
- Closed-source proprietary vendor-locked solutions (AirDrop, QuickShare) that do not work flexibly or natively on Linux / open-source environments.

## Solution
Dropit provides a zero-configuration, secure, local peer-to-peer file transfer engine:
1. Devices open Dropit and automatically discover each other on the local network.
2. Senders select target peer and files (via GUI drag-and-drop or CLI command).
3. Receiver sees a prompt showing sender identity, file names, and total size, and decides to Accept or Decline.
4. If accepted, data streams securely with bounded buffers, progress tracking, and speed calculation.
5. On completion, receiver validates SHA-256 checksums and atomically moves files to the target download directory.

## User Experience
- **Sender**: Discovers peer -> Selects peer -> Selects/drops files -> Waits for acceptance -> Monitors streaming progress -> Verified completion.
- **Receiver**: Discovered on LAN -> Receives transfer notification -> Accepts/Declines -> Shows download progress -> Files verified and saved.
- **CLI**: `dropit devices`, `dropit send <file> <peer>`, `dropit receive`.

