# System Patterns & Architectural Guidelines

## Layered Architecture

```text
┌──────────────────────────────────────────────────────────┐
│                    UI / CLI Layer                        │
│   (egui desktop GUI / clap terminal commands / events)   │
└────────────────────────────┬─────────────────────────────┘
                             │ Events & Control Requests
                             ▼
┌──────────────────────────────────────────────────────────┐
│                  Engine / Orchestrator                   │
│   (Coordinates discovery, incoming listener, transfers)  │
└───────┬────────────────────┬─────────────────────┬───────┘
        │                    │                     │
        ▼                    ▼                     ▼
┌──────────────┐    ┌────────────────┐    ┌────────────────┐
│  Discovery   │    │Transfer Domain │    │Filesystem / OS │
│ (UDP Beacon /│    │(State Machine, │    │ (Sanitization, │
│  Heartbeat)  │    │ Queue, Session)│    │ Stream I/O)    │
└──────────────┘    └────────┬───────┘    └────────────────┘
                             │
                             ▼
                    ┌────────────────┐
                    │ Protocol Layer │
                    │(Framing, Codec,│
                    │ Messages, Auth)│
                    └────────┬───────┘
                             │
                             ▼
                    ┌────────────────┐
                    │Network / Crypto│
                    │(TCP Streams,   │
                    │TLS/Noise/AEAD) │
                    └────────────────┘
```

## Key Design Patterns
1. **Explicit State Machines**: All transfer states are strictly typed enums (`Discovered`, `Negotiating`, `WaitingForApproval`, `Accepted`, `Transferring`, `Verifying`, `Completed`, `Cancelled`, `Failed`). Transitions are pure, deterministic functions.
2. **Actor / Event-driven Core**: The engine runs Tokio tasks and communicates with UI/CLI via asynchronous `tokio::sync::broadcast` and `mpsc` channels. No UI locks or blocking calls.
3. **Decoupled Framing & Codec**: Protocol frames are length-prefixed and strongly typed with `serde` and `tokio-util::codec`.
4. **Streaming with Backpressure**: Senders read files in bounded buffers (e.g. 64 KiB chunks) and write to the stream only as fast as the receiver can consume and verify.
5. **Path Sandboxing & Safe Writes**: Untrusted relative paths from remote peers are validated: rejecting `..`, absolute paths, symlinks, hidden files, or null bytes. Files write to temporary `.part` files and rename atomically upon successful SHA-256 verification.
6. **Persistent Cryptographic Identity**: Every device generates and stores a persistent UUID and Ed25519 / cryptographic key pair locally, decoupled from hostnames, usernames, or IP addresses.

