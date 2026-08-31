# Dropit

**Fast, private peer-to-peer file transfers over your local network.**

Dropit is an open-source local file transfer application engineered in safe Rust. It allows devices on the same Wi-Fi or Ethernet network to discover each other, negotiate transfers, and stream files directly between peers with cryptographic integrity verification.

---

## Features

- **Automatic LAN Discovery**: Finds nearby Dropit peers via UDP broadcast without requiring IP configurations or cloud relay servers.
- **Explicit Incoming Transfer Approval**: Senders cannot push files silently; receivers inspect the sender identity, file names, and total size before accepting or declining.
- **Fast Chunked Streaming**: Files are read and transmitted in bounded buffers with backpressure to prevent memory exhaustion on large files.
- **Cryptographic Integrity**: Every file is verified with SHA-256 upon completion before moving into the final destination directory.
- **Filesystem Traversal Protection**: Untrusted filenames and paths are strictly validated and sandboxed to prevent directory traversal and overwrite attacks.
- **Persistent Device Identity**: Generates unique, persistent device identifiers stored locally rather than relying on mutable hostnames.
- **CLI & Core Engine**: Designed from the ground up with a decoupled engine reusable across CLI commands and desktop user interfaces.

---

## Architecture Overview

```text
UI / CLI
   ↓
Application Engine (Orchestrator)
   ↓
Transfer Domain (State Machine & Queue)
   ↓
Protocol (Framing & Typed Messages)
   ↓
Networking (TCP Streaming & UDP Discovery)
   ↓
Filesystem / OS (Path Sandbox & Atomic Writes)
```

For detailed architectural diagrams and design specifications, see [knowledge/architecture/overview.md](knowledge/architecture/overview.md).

---

## Installation

### Prerequisites
- [Rust toolchain (1.80+)](https://rustup.rs/)
- Linux / macOS / Windows supported

### Building from Source

```bash
git clone https://github.com/davidovicbtw/dropit.git
cd dropit
cargo build --release
```

The resulting binaries will be available under `target/release/`.

---

## Usage

### Discovering Peers
```bash
dropit devices
```

### Sending a File
```bash
dropit send ./archive.tar.gz "<peer-id-or-name>"
```

### Receiving Files (Daemon Mode)
```bash
dropit receive --save-dir ~/Downloads
```

---

## Protocol Overview

1. **Beaconing**: Devices periodically broadcast UDP announcements with their `device_id`, `display_name`, listening TCP port, and protocol version.
2. **Handshake**: Initiating peer connects over TCP and exchanges structured `Hello` messages validating protocol compatibility.
3. **Transfer Negotiation**: Sender transmits a `TransferRequest` listing file names, sizes, and SHA-256 hashes.
4. **Approval**: Receiver issues `TransferResponse { accepted: true/false }`.
5. **Streaming**: Files are streamed sequentially in framed `DataChunk` packets.
6. **Integrity & Commit**: Receiver computes SHA-256 while streaming into temporary `.part` files. Upon matching the expected checksum, the file is atomically committed to the final destination.

---

## Security Model

- **Safe Rust**: 100% safe Rust without application-level `unsafe` blocks.
- **No Path Traversal**: Rejects relative `..` path segments, absolute root paths, hidden system files, and null bytes.
- **No In-Memory File Buffering**: Constant memory usage regardless of file size (10 MB or 100 GB).
- **Integrity Validation**: Corrupted or incomplete transfers are rejected and cleaned up before reaching the user's filesystem.

---

## Development & Testing

Run all quality checks and tests locally:

```bash
# Check compilation
cargo check

# Run unit and integration tests
cargo test

# Check formatting
cargo fmt --check

# Run linter
cargo clippy --workspace --all-targets
```

---

## Roadmap

- [x] Phase 1: Engine Foundation & State Machine
- [x] Phase 2: Device Identity & LAN Discovery
- [x] Phase 3: Framed Protocol & Codec
- [x] Phase 4: Path Sandboxing & Streaming File Transfers
- [ ] Phase 5: TLS 1.3 Transport Encryption
- [ ] Phase 6: Desktop GUI (egui / Slint)
- [ ] Phase 7: Transfer Resume Support

---

## License

Dropit is distributed under the MIT License. See [LICENSE](LICENSE) for details.

