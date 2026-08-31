# Engine Features History

This document logs architectural milestones and features implemented across Dropit development phases.

---

### [Phase 0 & 1 - Project Foundation, Discovery, Transfer Engine & CLI]
- Initialized safe Rust architecture (100% safe code, zero clippy warnings).
- **Persistent Device Identity**: Decoupled cryptographic UUID device identifiers (`DeviceId`) with persistent local storage under user config directory.
- **Protocol Framing & Codec**: 4-byte length-delimited wire codec (`ProtocolCodec`) with a 16 MiB maximum frame protection against DOS attacks.
- **Safe Filesystem Engine**:
  - `PathSanitizer` preventing directory traversal (`..`), absolute roots, hidden files, null bytes, and Windows drive syntax.
  - `FileWriter` writing incoming streams to temporary `.dropit.part` files and computing SHA-256 integrity hashes on the fly.
  - Atomic rename upon verified SHA-256 checksum and size validation.
- **LAN Discovery Engine**: UDP beacon broadcasting and listener with automatic TTL peer pruning and multi-interface support.
- **Dropit Orchestrator**: Async Tokio actor coordinating discovery, TCP server/client connections, and progress tracking.
- **CLI Commands**: Implemented `dropit devices`, `dropit send <file> <peer>`, `dropit receive`, `dropit status`.
- **Quality Assurance**: 100% test pass rate with unit tests and integration tests for multi-file transfer, decline handling, and security traversal attacks.
