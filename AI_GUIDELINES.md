# AI Guidelines for Dropit

This document outlines the rules and conventions that AI agents and contributors must follow when developing and maintaining the **Dropit** codebase.

---

## 1. Core Principles

- **100% Safe Rust**: Never use `unsafe` in application or domain code. Redesign using safe abstractions if needed.
- **Robust Error Handling**: Never use `unwrap()`, `expect()`, or `panic!()` in production paths. Use `Result`, `Option`, `?`, and strongly typed error enums (`thiserror`).
- **No Warning Suppression**: Never use `#[allow(...)]` to silence compiler or clippy warnings. Fix the underlying issue.
- **Bounded Resources**: Never load entire files into memory. Stream data in bounded chunks with backpressure.
- **Fail Closed**: Security and validation failures must fail closed. Path traversal, checksum mismatches, or unexpected messages immediately abort.
- **File Length Limit**: Source files must not exceed 800 lines. Functions must stay below 100 lines.
- **Documentation Standards**: All `pub` modules, structs, enums, traits, and functions must have detailed doc comments (`///`) with purpose, behavior, constraints, and error modes.

---

## 2. Language Policy

- **Source Code**: English only (identifiers, comments, documentation, UI strings, errors, logs, protocol fields).
- **External User Communication**: Turkish for user discussions and plan documentation (`implementation_plan.md`, `walkthrough.md`).

---

## 3. Architecture Boundaries

```text
UI / CLI
   ↓
Application Engine
   ↓
Transfer Domain
   ↓
Protocol
   ↓
Networking
   ↓
Filesystem / OS
```

- Keep layers decoupled.
- UI/CLI must not manage sockets or raw byte streams directly.
- The protocol layer must be independently testable without physical network I/O.
- Filesystem safety is enforced before any byte is written.

---

## 4. Documentation & Memory Bank Sync

Whenever substantial changes or bug fixes are applied:
1. Update `knowledge/history/bug_fixes.md` or `knowledge/history/engine_features.md`.
2. Update `memory-bank/activeContext.md` and `memory-bank/progress.md`.
3. Ensure `cargo check`, `cargo build`, `cargo test`, `cargo fmt --check`, and `cargo clippy --workspace --all-targets` pass with zero warnings.

