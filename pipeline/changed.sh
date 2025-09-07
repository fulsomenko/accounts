#!/usr/bin/env bash

set -euo pipefail

NAMESPACE="${1:-accounting}"

ESCAPED_NAMESPACE=$(printf '%s\n' "$NAMESPACE" | sed 's/[\/&]/\\&/g')

CHANGED=$(
  pnpx @changesets/cli status \
    | grep -oP "(?<=@${ESCAPED_NAMESPACE}/)[^\s\x1b]+" \
    | sort -u \
    | awk 'NF'
)

echo "$CHANGED"

