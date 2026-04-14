#!/usr/bin/env bash
set -euo pipefail

CHANGESET_DIR=".changeset"
OUTPUT="CHANGELOG.md"

if [[ ! -d "$CHANGESET_DIR" ]]; then
  echo "No .changeset directory found."
  exit 0
fi

CHANGESETS=("$CHANGESET_DIR"/*.md)

if [[ ${#CHANGESETS[@]} -eq 0 ]] || [[ ! -f "${CHANGESETS[0]}" ]]; then
  echo "No changesets to aggregate."
  exit 0
fi

echo "Aggregating ${#CHANGESETS[@]} changeset(s) into $OUTPUT..."

# Prepend to existing changelog
TEMP=$(mktemp)
DATE=$(date +%Y-%m-%d)

echo "## $(date +%Y-%m-%d)" > "$TEMP"
echo "" >> "$TEMP"

for f in "${CHANGESETS[@]}"; do
  [[ "$f" == "$CHANGESET_DIR/README.md" ]] && continue
  # Extract content after frontmatter
  awk '/^---$/{n++; next} n==2' "$f" >> "$TEMP"
done

echo "" >> "$TEMP"

if [[ -f "$OUTPUT" ]]; then
  cat "$OUTPUT" >> "$TEMP"
fi

mv "$TEMP" "$OUTPUT"
echo "Done: $OUTPUT updated."
