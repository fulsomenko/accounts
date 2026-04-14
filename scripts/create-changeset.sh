#!/usr/bin/env bash
set -euo pipefail

CHANGESET_DIR=".changeset"
mkdir -p "$CHANGESET_DIR"

# Generate a unique ID
ID=$(date +%s)-$(head -c 4 /dev/urandom | xxd -p)
FILE="$CHANGESET_DIR/$ID.md"

echo "Creating changeset: $FILE"
echo ""

# Prompt for bump type
echo "Bump type? [patch/minor/major] (default: patch)"
read -r BUMP_TYPE
BUMP_TYPE="${BUMP_TYPE:-patch}"

# Prompt for summary
echo "Summary (one line):"
read -r SUMMARY

cat > "$FILE" <<EOF
---
bump: $BUMP_TYPE
---

$SUMMARY
EOF

echo ""
echo "Changeset created: $FILE"
echo "Commit it with: git add $FILE && git commit -m 'chore: add changeset'"
