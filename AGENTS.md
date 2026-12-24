# Coffee game

Cozy coffee shop RPG. Bevy 0.20, pinned. Play with `cargo play` (optimised, first build about 5 minutes), work with `cargo dev`.

- `docs/design.md` holds what the game should be. Read it before designing anything.
- Check Bevy APIs in the pinned source or docs.rs, not from memory.
- `crates/sim` is plain Rust with no Bevy dependency: rules, mini games, tastes, dialogue, economy, paths. Test gameplay there with `cargo test -p coffee-sim`.
- `src/` shows the sim. `Mode` in `src/main.rs` says what the player is doing; the valley stands still outside `Mode::World`. Map coordinates are pixels with y pointing down; `world::place` converts them.
- Images, sounds, fonts and `sketches.bin` are in Git LFS (`.gitattributes`). If the build or the game chokes on them, they are still pointers: `git lfs install && git lfs pull`. Put new binary formats under LFS before the first commit.
- `art/` generates every sprite sheet, the ground and the map in `assets/`. Edit the generator, not the PNG, then run `art/make.sh`. The map layout, collision and interaction spots live in `art/world.py`.
- What stands where follows from the place: `BIOMES` in `art/world.py` says what grows, how many stones lie there and how much undergrowth covers the ground, `WAYS` which kind of path leads through (paved, cart track, trail, planks ...). Everything else is put down by hand in `layout`, for a reason that belongs to its area.
- Feet: `SOLID` and `SEVERAL` in `art/world.py` say where an object stands in the way, `flat=True` that people walk on top of it. `world.py` reports objects without a foot, feet that do not match the picture, and gaps that are too narrow. The demo parts `solid` and `solid_too` run into one of everything from all sides.
- Plants and stones are models in `art/models/plants.py`. `art/.venv/bin/python art/sculpt.py [name ...]` renders them with Blender to sheets with two texels per map pixel, about 6 minutes for all, then run `art/make.sh`. Sizes, foot and tags stand in `SHEETS` in `sculpt.py`. `sheets.json` gives sizes in map pixels and the `density`.
- Light: `src/light.rs` and `assets/shaders/light.wesl`. Every sheet that stands in the valley has a relief in `assets/relief/` that says where each pixel faces and how high it is; `art/relief.py` works it out for painted sheets and explains the channels. Shadows come from it, so paint no strong ones. A `Lamp` sits at the foot of its lamp and knows its height. Check with the demo part `light`.
- The generators need `python -m venv art/.venv && art/.venv/bin/pip install -r art/requirements.txt`, and audio also needs `ffmpeg`. The game itself runs without them.
- `audio/` generates every sound in `assets/sounds/`, partly from the clips in `audio/recordings/`: `audio/make.py [name ...]`, then `audio/check.py`. Balance the mix in the table at the top of `src/sound.rs`, not in the files.
- Check changes in the real game with `./demo.sh <empty folder> [part ...]`; the parts are listed in `src/demo.rs`. It plays with key presses on an invisible display without sound, several parts at a time depending on the cores, saves screenshots, and logs checks, frame rate and memory. It reports text that leaves its box or covers other text; `screens` visits every menu, so extend it with each new one. It needs `sway` and limits each part to 100 s. It does not press mouse buttons. Look at the screenshots.
- The trailer: `trailer/film.sh <folder> [scene ...]` films the scenes in `src/demo/film.rs` frame by frame, `art/.venv/bin/python trailer/cut.py <folder> <trailer.mp4>` cuts them to the music in `trailer/score.py`. The list of shots is at the top of `cut.py`. Keep the films out of git.
- The coffee bench is `src/games/bench/`, one file per tool. `crates/sim/src/brew.rs` has the physics and `recipes.rs` the recipes. After changing a latte pattern, run `cargo run --release -p coffee-sim --example sketches`.
- Skill trees: `crates/sim/src/skills.rs` has the nodes, bonuses and experience, `arbor.rs` paints the wood, `src/skills.rs` is the screen (K). A new `Stat` or `Perk` does nothing until the rules ask for it with `stat` or `knows_how`. Node ids are in saves, so never reuse one.
- The shapes of the small trees are in `figures.rs`: buds and threads, and the picture behind them.
- What E can do comes from `offer` in `src/interact.rs` and is shown by `src/prompt.rs`. Work goes first, things that are only for fun are `quiet` and live in `crates/sim/src/pastimes.rs` (which object can do what, lines, gifts, wet clothes) and `src/touch.rs`. A new object needs an entry in `Thing::of`.
- `~` in the map's walls is water and `-` a bridge over it. `player.rs` decides between wading, swimming and passing below a bridge. `crates/sim/src/river.rs` says how the water flows, and `src/stream.rs` shows fish and foam.
- People are drawn by one rig in `art/people.py`. Steps follow the distance walked, so `STEPS` there and the walk cycles in `src/player.rs` belong together, as do `SWING` in `art/wild.py` and the ride in `src/touch.rs`.
- Strips with a duration of 0 (`WIND` in `art/px.py`) go from bent left to bent right. `src/anim.rs` picks the frame from the wind at that place.
- Axe and pickaxe: `crates/sim/src/swing.rs` has the timing and damage, `src/tools.rs` the swinging in the valley. Trees and rocks to work on are the `Tree` and `Rock` spots in `art/world.py`.
- Hardness, edges and healing of trees and rocks are in `swing.rs` (`Grain`), what forged parts do in `gear.rs`. `forge.rs` simulates the bar, `src/games/forge.rs` shows it.
- The backpack is a rigid body simulation with `rapier2d` in `crates/sim/src/pack.rs` (`Bag`), shown over the running valley by `src/bag.rs`. It has no mode of its own. `belongings.rs` knows what is stored, carried or lies around: give finds to the player with `find`, not `add_materials`. The sizes in `pack::extent` and `pack::room` must match `pack_things` and `ROOMS` in `art/smithy.py`.
- `crates/sim/src/matter.rs` decides what happens to things that lie around (heat, water, burning, drifting) and to campfires, `src/matter.rs` shows it. Nothing may disappear: whatever uses something up has to leave something behind.
- `crates/sim/src/rain.rs` knows the weather of every day, `pastimes.rs` (`Bather`) how warm and wet the player is.
- `crates/sim/src/roast.rs` works in °C. What a drum stands is in `gear::limits`. After changing it, `every_level_can_be_reached_with_care` and the demo parts `beans` and `melt` say whether it can still be played.
- Washing is a small particle simulation in `crates/sim/src/water.rs`. `cargo test -p coffee-sim -- --ignored --nocapture` prints how long a frame takes.
- Belts: `crates/sim/src/belts.rs` and `conveyor.rs` (painting), `src/belts.rs` for laying and showing them.
- Paint large pictures in the sim crate, because the game crate is not optimised in dev builds, and only when something changes.
- Measure speed with `SIZE=2560x1440 ./demo.sh <empty folder> speed`, alone and before and after a change. It draws without waiting for the screen and prints frame times and memory. Aim for well over 120 fps. Thousands of plants stand on the map, so systems that run every frame should skip what is out of sight.
- Load pictures with `anim::picture`, which keeps them only on the graphics card.
- Read keys through `Controls` (`src/controls.rs`), so that keys remapped in the system work.
- `.cargo/config.toml` caps everything cargo runs at 2 GB of memory. The game needs 350 to 450 MB. Keep the cap.
- The save is `~/.local/share/coffee-game/save.json`, written every game hour, at night and on quitting. New fields in `Game` need `#[serde(default)]`, because players have saves. Settings are in `settings.json` next to it.
- Tell the user promptly when builds get slow, something keeps causing trouble, or a different engine or architecture would be better. Give numbers.
