#!/usr/bin/env bash
set -euo pipefail

echo "=== Release Validation ==="

echo ""
echo "1. Checking workspace builds cleanly..."
cargo build --workspace --locked
echo "   OK"

echo ""
echo "2. Running full test suite..."
cargo test --workspace --locked
echo "   OK"

echo ""
echo "3. Running clippy..."
cargo clippy --all-targets --all-features --locked -- -D warnings
echo "   OK"

echo ""
echo "4. Checking formatting..."
cargo fmt --all -- --check
echo "   OK"

echo ""
echo "5. Checking crate versions..."
cargo metadata --no-deps --format-version 1 --locked \
  | jq -r '.packages[] | "   \(.name) = \(.version)"'

echo ""
echo "=== All checks passed. Ready to publish. ==="
