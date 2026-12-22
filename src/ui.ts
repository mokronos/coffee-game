import type Phaser from "phaser"

export const VIEW = { width: 480, height: 270 }
/** Screen pixels per art pixel. */
export const SCALE = 3

/** Shows the whole view, so scenes can use art pixels as coordinates. */
export const frame = (scene: Phaser.Scene) =>
  scene.cameras.main.setZoom(SCALE).centerOn(VIEW.width / 2, VIEW.height / 2)

export const text = (scene: Phaser.Scene, x: number, y: number, size: number, content = "") =>
  scene.add.text(x, y, content, {
    fontFamily: "Jersey10",
    fontSize: `${size}px`,
    color: "#fffaea",
    stroke: "#2b1a24",
    strokeThickness: 2,
    resolution: SCALE,
  })

const COINS = "coins"
export const coins = (scene: Phaser.Scene): number => scene.registry.get(COINS) ?? 0
export const earn = (scene: Phaser.Scene, amount: number) => scene.registry.set(COINS, coins(scene) + amount)
