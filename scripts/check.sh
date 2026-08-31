#!/usr/bin/env bash
set -euo pipefail

echo "=== 1. Checking Formatting ==="
cargo fmt --check

echo "=== 2. Checking Compilation ==="
cargo check --workspace --all-targets

echo "=== 3. Running Clippy Lints ==="
cargo clippy --workspace --all-targets -- -D warnings

echo "=== 4. Running Test Suite ==="
cargo test --workspace

echo "=== All Checks Passed Successfully! ==="

