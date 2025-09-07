#!/usr/bin/env bash

IMPURE_FLAG=""

for arg in "$@"; do
  if [[ "$arg" == "--impure" ]]; then
    IMPURE_FLAG="$arg"
  fi
done

if [[ ! -s changed.txt ]]; then
  echo "No changed packages detected, skipping build."
  exit 0
fi

while read -r pkg; do
  echo "Building package $pkg"
  
  if nix build ".#${pkg}" ${IMPURE_FLAG:+$IMPURE_FLAG}; then
    if [ -e result ]; then
      mkdir -p artifacts/"$pkg"
      rsync -avL --exclude='node_modules' result/ artifacts/"$pkg"/
      echo "Build successful for $pkg"
    fi
  else
    echo "Build failed for $pkg"
    exit 1
  fi
done < changed.txt
