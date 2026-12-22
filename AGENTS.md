# Coffee game

Cozy coffee shop RPG. Bevy 0.20, pinned. Run with `cargo dev`.

- Check Bevy APIs in the pinned source or docs.rs, not from memory.
- `crates/sim` is plain Rust with no Bevy dependency: rules, mini games, tastes, dialogue, economy, paths. Test gameplay there with `cargo test -p coffee-sim`.
- `src/` shows the sim. `Mode` in `src/main.rs` says what the player is doing; the valley stands still outside `Mode::World`. Map coordinates are pixels with y pointing down; `world::place` converts them.
- `art/` generates every sprite sheet, the ground and the map in `assets/`. Edit the generator, not the PNG, then run `art/make.sh`. The map layout, collision and interaction spots live in `art/world.py`.
- `audio/` generates every sound in `assets/sounds/`: `audio/make.py [name ...]`, then `audio/check.py`. Balance the mix in the table at the top of `src/sound.rs`, not in the files.
- Check changes in the real game with `./demo.sh <empty folder> [part ...]`; the parts are listed in `src/demo.rs`. It plays with key presses on an invisible display without sound, three parts at a time, saves screenshots, and logs checks, frame rate and memory. It does not press mouse buttons. Look at the screenshots.
- Read keys through `Controls` (`src/controls.rs`), never by physical position, so that remapped keyboards work.
- `.cargo/config.toml` caps everything cargo runs at 2 GB of memory. The game needs about 500 MB. Keep the cap.
- The save is `~/.local/share/coffee-game/save.json`, written every game hour, at night and on quitting. New fields in `Game` need `#[serde(default)]`, because players have saves. Settings are in `settings.json` next to it.
- Tell the user promptly when builds get slow, something keeps causing trouble, or a different engine or architecture would be better. Give numbers.
