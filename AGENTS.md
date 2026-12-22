# Coffee game (Phaser + TypeScript)

Cozy coffee shop RPG. Phaser 4, Vite, Effect 4. Run with `bun run dev`.
This is the `phaser` branch; `main` holds the Bevy version of the same slice.

- `src/sim/` is plain TypeScript with no Phaser imports. Test gameplay there with `bun run test`.
- Effect owns startup, validation and other boundaries. Per-frame code stays plain TypeScript.
- Check Effect against `node_modules/effect/AGENTS.md`, which matches the installed version.
- `art/` generates every sprite sheet in `assets/`. Edit the generator, not the PNG, then run `art/make.sh`.
- Tell the user promptly when builds get slow, something keeps causing trouble, or a different engine or architecture would be better. Give numbers.
