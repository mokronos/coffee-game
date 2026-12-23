#!/usr/bin/env bash
# Films scenes of the real game on an invisible display. Usage: trailer/film.sh <folder> [scene ...]
# The scenes are in src/demo/film.rs. A folder with everything needs about 3 GB.
set -euo pipefail
folder=$(realpath -m "$1"); shift
scenes=("$@"); [ ${#scenes[@]} -gt 0 ] || scenes=(pans farm wash dry roast melt bench sand drip toss cafe day wild pack water fire brick rain forge pottery belts skills festival rest title)

cd "$(dirname "$0")/.."
cargo build --release --quiet --features dev
film() {
  local to="$folder/$1"
  rm -rf "$to"; mkdir -p "$to"
  cat > "$to/sway.conf" <<CONF
xwayland disable
output * resolution 1920x1080
default_border none
exec sh -c 'cd "$(pwd)" && COFFEE_DEMO="$to" COFFEE_PART="film_$1" nice -n 10 cargo run --release --quiet --features dev > "$to/log" 2>&1; swaymsg exit'
CONF
  env -u DISPLAY -u WAYLAND_DISPLAY -u SWAYSOCK WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 timeout 900 sway --unsupported-gpu -c "$to/sway.conf" > "$to/sway.log" 2>&1 || true
  grep -hE "demo (take|stuck|finished)|panicked" "$to/log" | sed "s/\x1b\[[0-9;]*m//g; s/^[^ ]* */$1: /" || true
}
for scene in "${scenes[@]}"; do
  while [ "$(jobs -rp | wc -l)" -ge "${AT_ONCE:-4}" ]; do wait -n; done
  film "$scene" &
done
wait
