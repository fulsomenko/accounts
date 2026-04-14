#!/usr/bin/env bash
set -euo pipefail

# Publish in dependency order (lowest → highest)
CRATES=(
  "accounting-core"
  "accounting-domain"
  "accounting-persistence"
  "accounting-service"
  "accounting-tui"
  "accounting-cli"
  "accounting-mcp"
)

DRY_RUN="${DRY_RUN:-false}"

for crate in "${CRATES[@]}"; do
  echo "Publishing $crate..."
  if [[ "$DRY_RUN" == "true" ]]; then
    cargo publish --dry-run -p "$crate"
  else
    cargo publish -p "$crate"
    # Wait for crates.io to index before publishing dependents
    sleep 30
  fi
done

echo "All crates published."
