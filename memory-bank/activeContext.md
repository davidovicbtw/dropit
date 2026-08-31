# Active Context: Dropit

## Current Status
- Project initialization, architecture, and foundational core engine complete.
- All unit and integration tests passing (`13/13 passed`).
- `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` passing with zero warnings.
- Git repository prepared for initial commit.

## Active Components
- **`src/identity/`**: Persistent device UUID & display name.
- **`src/discovery/`**: UDP broadcast beacons & peer registry with TTL pruning.
- **`src/protocol/`**: Length-delimited framing & typed JSON wire protocol.
- **`src/filesystem/`**: Path traversal sandboxing, bounded chunk streaming, atomic `.part` writing, and SHA-256 validation.
- **`src/transfer/`**: State machine, speed calculation, progress reporting.
- **`src/engine/`**: Full Tokio orchestrator for TCP transfers & peer discovery.
- **`src/cli/`**: Full CLI commands (`devices`, `send`, `receive`, `status`).

## Next Steps
1. Create GitHub repository using `gh repo create dropit --public --source=.` (if desired by user).
2. Commit initial project foundation using `feat: initialize project`.
3. Plan future iterations (TLS 1.3 encryption layer, GUI frontend with egui/Slint, transfer resume).
