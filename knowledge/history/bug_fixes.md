# Bug Fixes & Postmortems

This document tracks all bugs, security issues, and regressions fixed in the Dropit codebase.

---

### 1. Cross-Platform Windows Path Traversal Sanitize
- **Issue**: On Unix platforms, backslash paths such as `c:\windows\system32` were initially parsed as single filename components instead of directory separators/drive paths.
- **Fix**: Updated `PathSanitizer` to normalize backslashes to `/`, reject path segments containing `:` (Windows drive letters / alternate streams), and enforce that all relative paths stay strictly contained in the target base directory.
- **Verification**: Covered by unit and integration tests in `src/filesystem/sanitizer.rs` and `tests/transfer_integration_test.rs`.

### 2. Broadcast Channel Event Cloning
- **Issue**: `EngineEvent` contained a non-cloneable `oneshot::Sender<bool>` which prevented using it across `tokio::sync::broadcast`.
- **Fix**: Refactored `DropitEngine` to store pending transfer approvals in an internal concurrent map `pending_approvals` and exposed `respond_transfer(transfer_id, accept)`. `EngineEvent` now derives `Clone`, `Debug`, `Serialize`, `Deserialize`.
