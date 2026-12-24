#!/usr/bin/env bash
# Plays scripted parts on an invisible display and prints what happened.
# Usage: [SIZE=1440x810] ./demo.sh <empty folder> [tour farm wild beans cafe bench pots boiled iced screens world craft gadgets story paper festival areas light growth belts pack forge hard touch solid solid_too fire water rain melt soak speed]
set -euo pipefail
folder=$(realpath "$1"); shift
parts=("$@"); [ ${#parts[@]} -gt 0 ] || parts=(tour farm wild beans cafe bench pots boiled iced screens world craft gadgets story paper festival areas light growth belts pack forge hard touch solid solid_too fire water rain melt)
cargo build --quiet --features dev
play() {
  local part=$1
  mkdir -p "$folder/$part"
  cat > "$folder/$part/sway.conf" <<CONF
xwayland disable
output * resolution ${SIZE:-1440x810}
default_border none
exec sh -c 'cd "$(pwd)" && COFFEE_DEMO="$folder/$part" COFFEE_PART="$part" nice -n 10 cargo run --quiet --features dev > "$folder/$part/log" 2>&1; swaymsg exit'
CONF
  env -u DISPLAY -u WAYLAND_DISPLAY -u SWAYSOCK WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
    timeout 100 sway --unsupported-gpu -c "$folder/$part/sway.conf" > "$folder/$part/sway.log" 2>&1 || true
}
for part in "${parts[@]}"; do
  while [ "$(jobs -rp | wc -l)" -ge $(($(nproc) * 3 / 4)) ]; do wait -n; done
  play "$part" &
done
wait
for part in "${parts[@]}"; do
  echo "== $part"
  grep -hE "demo|ERROR|panicked" "$folder/$part/log" | sed 's/\x1b\[[0-9;]*m//g; s/^[^ ]* *//' || true
done
