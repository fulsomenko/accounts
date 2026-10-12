#!/usr/bin/env bash
set -euo pipefail

BUMP_TYPE="${1:-patch}"

if [[ ! "$BUMP_TYPE" =~ ^(patch|minor|major)$ ]]; then
  echo "Usage: $0 [patch|minor|major]"
  exit 1
fi

echo "Bumping $BUMP_TYPE version for the workspace..."
cargo set-version --workspace --bump "$BUMP_TYPE"

echo "Done. Run 'cargo build --workspace' to verify."
