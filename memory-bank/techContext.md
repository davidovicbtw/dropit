# Tech Context: Dropit

## Technologies & Stack
- **Language**: Rust (Edition 2021 / 1.80+)
- **Async Runtime**: `tokio` (multi-threaded async runtime with `time`, `net`, `fs`, `sync`, `io-util`)
- **Protocol Serialization**: `serde`, `serde_json`, `bytes`, `tokio-util`
- **Cryptography & Hashing**: `sha2`, `hex`, `ring` / `ed25519-dalek` / `chacha20poly1305`
- **Error Handling**: `thiserror` for library domain errors, `anyhow` for top-level entrypoints
- **Logging & Tracing**: `tracing`, `tracing-subscriber`
- **CLI Interface**: `clap` with derive features
- **Identity & Time**: `uuid` (v4), `chrono` (UTC timestamps)
- **Filesystem & OS Utilities**: `directories` for standard base directories (`XDG_CONFIG_HOME`, `XDG_DOWNLOAD_DIR`), `socket2` for socket configuration.

## Development & Quality Constraints
- Rust compiler and toolchain: Cargo 1.98.0 / rustc 1.98.0
- Memory Safety: 100% safe Rust (zero `unsafe`).
- Clean Lints: `cargo clippy --workspace --all-targets` must pass without warnings or allowances.
- Formatted Code: `cargo fmt --check` must pass.
- Bounded file size: max 800 lines per file, max 100 lines per function.

