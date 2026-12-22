# Coffee game

Cozy coffee shop RPG. Bevy 0.20, pinned. Run with `cargo dev`.

- `docs/design.md` holds what the game should be. Read it before designing anything.
- Check Bevy APIs in the pinned source or docs.rs, not from memory.
- `crates/sim` is plain Rust with no Bevy dependency: rules, mini games, tastes, dialogue, economy, paths. Test gameplay there with `cargo test -p coffee-sim`.
- `src/` shows the sim. `Mode` in `src/main.rs` says what the player is doing; the valley stands still outside `Mode::World`. Map coordinates are pixels with y pointing down; `world::place` converts them.
- Images, sounds, fonts and `sketches.bin` are in Git LFS (`.gitattributes`). If the build or the game chokes on them, they are still pointers: `git lfs install && git lfs pull`. Put new binary formats under LFS before the first commit.
- `art/` generates every sprite sheet, the ground and the map in `assets/`. Edit the generator, not the PNG, then run `art/make.sh`. The map layout, collision and interaction spots live in `art/world.py`.
- The generators need `python -m venv art/.venv && art/.venv/bin/pip install -r art/requirements.txt`, and audio also needs `ffmpeg`. The game itself runs without them.
- `audio/` generates every sound in `assets/sounds/`, partly from the clips in `audio/recordings/`: `audio/make.py [name ...]`, then `audio/check.py`. Balance the mix in the table at the top of `src/sound.rs`, not in the files.
- Check changes in the real game with `./demo.sh <empty folder> [part ...]`; the parts are listed in `src/demo.rs`. It plays with key presses on an invisible display without sound, several parts at a time depending on the cores, saves screenshots, and logs checks, frame rate and memory. It reports text that leaves its box or covers other text; `screens` visits every menu, so extend it with each new one. It needs `sway` and limits each part to 100 s. It does not press mouse buttons. Look at the screenshots.
- The coffee bench is `src/games/bench/`, one file per tool. `crates/sim/src/brew.rs` has the physics and `recipes.rs` the recipes. After changing a latte pattern, run `cargo run --release -p coffee-sim --example sketches`.
- Read keys through `Controls` (`src/controls.rs`), so that keys remapped in the system work.
- `.cargo/config.toml` caps everything cargo runs at 2 GB of memory. The game needs about 500 MB. Keep the cap.
- The save is `~/.local/share/coffee-game/save.json`, written every game hour, at night and on quitting. New fields in `Game` need `#[serde(default)]`, because players have saves. Settings are in `settings.json` next to it.
- Tell the user promptly when builds get slow, something keeps causing trouble, or a different engine or architecture would be better. Give numbers.
