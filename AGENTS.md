# Coffee game

Cozy coffee shop RPG. Bevy 0.20, pinned. Run with `cargo dev`.

- Check Bevy APIs in the pinned source or docs.rs, not from memory.
- `crates/sim` is plain Rust with no Bevy dependency. Test gameplay there with `cargo test -p coffee-sim`.
- `art/` generates every sprite sheet in `assets/`. Edit the generator, not the PNG, then run `art/make.sh`.
- Tell the user promptly when builds get slow, something keeps causing trouble, or a different engine or architecture would be better. Give numbers.
