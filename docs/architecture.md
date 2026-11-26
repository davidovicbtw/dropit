# Architecture Overview: Dropit

## 1. System Layers

```text
┌─────────────────────────────────────────────────────────────┐
│                    UI / CLI Layer                           │
│  - egui desktop UI & clap terminal commands                 │
│  - Receives async EngineEvent stream                        │
│  - Sends user actions (SelectFiles, Approve, Cancel)        │
└──────────────────────────────┬──────────────────────────────┘
                               │
                               ▼
┌─────────────────────────────────────────────────────────────┐
│                 Engine / Orchestrator                       │
│  - Coordinates Discovery, Incoming Listener & Transfers     │
│  - Manages session lifecycle and approval channels          │
└──────────┬───────────────────┬───────────────────┬──────────┘
           │                   │                   │
           ▼                   ▼                   ▼
┌──────────────────┐  ┌─────────────────┐  ┌──────────────────┐
│  Discovery       │  │ Transfer Domain │  │ Filesystem / OS  │
│  - UDP Beacons   │  │ - State Machine │  │ - Path Sanitizer │
│  - Peer Registry │  │ - Progress & ETA│  │ - Chunked Stream │
│  - Multi-IF      │  │ - Queue Manager │  │ - Atomic Rename  │
└──────────────────┘  └────────┬────────┘  └──────────────────┘
                               │
                               ▼
                      ┌─────────────────┐
                      │ Protocol Layer  │
                      │ - Wire Framing  │
                      │ - Codec         │
                      │ - Message Enums │
                      └────────┬────────┘
                               │
                               ▼
                      ┌─────────────────┐
                      │ Network / Crypto│
                      │ - TCP Async I/O │
                      │ - TLS / AEAD    │
                      │ - Integrity SHA │
                      └─────────────────┘
```

## 2. Safety & Security Guarantees
- **Strict Path Sanitization**: Rejects any relative component navigating up (`..`), absolute paths, null bytes, or dangerous control characters.
- **Atomic Writes**: Incoming files are written as `.part` files and only renamed to target destination once the full SHA-256 integrity hash is computed and verified.
- **Fail Closed**: Any frame decode error, hash mismatch, or unapproved transfer immediately terminates the session and cleans up partial artifacts.
- **No Unsafe Code**: All codebase components adhere to 100% safe Rust.

