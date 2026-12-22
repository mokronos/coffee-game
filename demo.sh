#!/usr/bin/env bash
# Plays the scripted parts and prints what happened. Usage: ./demo.sh <screenshot folder> [tour farm cafe]
set -euo pipefail
folder=$(realpath "$1"); shift
parts=("${@:-tour farm cafe}")
cargo build --quiet --features dev
for part in ${parts[@]}; do
  COFFEE_DEMO="$folder" COFFEE_PART="$part" cargo run --quiet --features dev > "$folder/$part.log" 2>&1 &
done
for job in $(jobs -p); do wait "$job" || echo "a part failed"; done
grep -hE "demo|ERROR|panicked" "$folder"/{tour,farm,cafe}.log 2>/dev/null | sed 's/\x1b\[[0-9;]*m//g; s/^[^ ]* *//'
