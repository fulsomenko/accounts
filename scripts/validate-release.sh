#!/usr/bin/env bash
set -euo pipefail

CRATES=(
  "accounting-core"
  "accounting-domain"
  "accounting-persistence"
  "accounting-service"
  "accounting-tui"
  "accounting-cli"
  "accounting-mcp"
)

echo "=== Release Validation ==="

echo ""
echo "1. Checking workspace builds cleanly..."
cargo build --workspace
echo "   OK"

echo ""
echo "2. Running full test suite..."
cargo test --workspace
echo "   OK"

echo ""
echo "3. Running clippy (pedantic)..."
cargo clippy --all-targets --all-features -- -D warnings
echo "   OK"

echo ""
echo "4. Checking formatting..."
cargo fmt --all -- --check
echo "   OK"

echo ""
echo "5. Checking crate versions..."
for crate in "${CRATES[@]}"; do
  version=$(cargo metadata --no-deps --format-version 1 \
    | jq -r ".packages[] | select(.name == \"$crate\") | .version")
  echo "   $crate = $version"
done

echo ""
echo "=== All checks passed. Ready to publish. ==="
