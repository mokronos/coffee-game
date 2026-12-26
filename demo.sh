#!/usr/bin/env bash
# Plays scripted parts on an invisible display and prints what happened.
# Usage: [SIZE=1440x810] [COFFEE_LANGUAGE=en] ./demo.sh <empty folder> [tour farm wild beans cafe bench pots boiled iced screens trees world craft gadgets story paper festival areas light growth belts pack forge hard touch solid solid_too fire water rain rough mild stash labour useful saves falls house looks melt party soak speed]
set -euo pipefail
folder=$(realpath "$1"); shift
export COFFEE_LANGUAGE=${COFFEE_LANGUAGE:-en}
parts=("$@"); [ ${#parts[@]} -gt 0 ] || parts=(tour farm wild beans cafe bench pots boiled iced screens trees world craft gadgets story paper festival areas light growth belts pack forge hard touch solid solid_too fire water rain rough mild stash labour useful saves falls house looks melt party)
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
    timeout ${2:-100} sway --unsupported-gpu -c "$folder/$part/sway.conf" > "$folder/$part/sway.log" 2>&1 || true
}
# Half the cores that are idle, and no more games than fit into half of the free memory.
at_once() {
  awk -v cores="$(nproc)" 'FILENAME == "/proc/loadavg" { idle = cores - $1 } /MemAvailable/ { room = $2 / 2 / 600000 } END { n = int(idle / 2 < room ? idle / 2 : room); print (n < 2 ? 2 : n) }' /proc/loadavg /proc/meminfo
}
# Other programs use the graphics card too. A game takes about 700 MB of it, a few seconds after it starts.
is_card_full() {
  command -v nvidia-smi > /dev/null && [ "$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits | head -1)" -lt 1700 ]
}
for part in "${parts[@]}"; do
  while [ "$(jobs -rp | wc -l)" -ge "$(at_once)" ]; do wait -n; done
  while is_card_full; do sleep 2; done
  # Three games that play with each other.
  if [ "$part" = party ]; then
    for one in host friend third; do play "$one" 170 & done
  else
    play "$part" &
  fi
  sleep 3
done
wait
for part in $(printf '%s\n' "${parts[@]}" | sed 's/^party$/host friend third/'); do
  echo "== $part"
  grep -hE "demo|ERROR|panicked" "$folder/$part/log" | sed 's/\x1b\[[0-9;]*m//g; s/^[^ ]* *//' | awk '!seen[$0]++' || true
done
