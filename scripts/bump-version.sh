#!/usr/bin/env bash
set -euo pipefail

CRATES=(
  "crates/accounting-core"
  "crates/accounting-domain"
  "crates/accounting-persistence"
  "crates/accounting-service"
  "crates/accounting-tui"
  "crates/accounting-cli"
  "crates/accounting-mcp"
)

BUMP_TYPE="${1:-patch}"

if [[ ! "$BUMP_TYPE" =~ ^(patch|minor|major)$ ]]; then
  echo "Usage: $0 [patch|minor|major]"
  exit 1
fi

echo "Bumping $BUMP_TYPE version for all accounting crates..."

for crate in "${CRATES[@]}"; do
  echo "  Bumping $crate..."
  (cd "$crate" && cargo set-version --bump "$BUMP_TYPE")
done

echo "Done. Run 'cargo build --workspace' to verify."
