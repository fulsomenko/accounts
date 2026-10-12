#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
status=0

while IFS= read -r manifest; do
  while IFS= read -r dep_path; do
    case "$dep_path" in
      /*) resolved="$(realpath -m "$dep_path")" ;;
      *) resolved="$(realpath -m "$(dirname "$manifest")/$dep_path")" ;;
    esac
    case "$resolved" in
      "$root" | "$root"/*) ;;
      *)
        echo "${manifest#"$root"/}: path outside the repository: $dep_path"
        status=1
        ;;
    esac
  done < <(sed -nE 's/.*\bpath *= *"([^"]+)".*/\1/p' "$manifest")
done < <(find "$root" -name Cargo.toml -not -path '*/target/*' | sort)

exit "$status"
