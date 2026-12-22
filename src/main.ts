import { Effect } from "effect"
import Phaser from "phaser"
import fontUrl from "../assets/fonts/Jersey10.ttf?url"
import { LatteScene } from "./latte.ts"
import { type Sheet, Sheets } from "./sheets.ts"
import { ShopScene } from "./shop.ts"
import { SCALE, VIEW } from "./ui.ts"

class LoadScene extends Phaser.Scene {
  constructor(private readonly sheets: ReadonlyArray<Sheet>) {
    super("load")
  }

  preload() {
    this.load.font("Jersey10", fontUrl, "truetype")
    for (const { name, url, file } of this.sheets) {
      const { w, h } = file.frames[0]!.frame
      this.load.spritesheet(name, url, { frameWidth: w, frameHeight: h })
    }
  }

  create() {
    for (const { name, file } of this.sheets) {
      for (const tag of file.meta.frameTags) {
        this.anims.create({
          key: `${name}/${tag.name}`,
          frames: this.anims.generateFrameNumbers(name, { start: tag.from, end: tag.to }),
          frameRate: 1000 / file.frames[tag.from]!.duration,
          repeat: -1,
        })
      }
    }
    this.scene.start("shop")
  }
}

const game = Effect.gen(function*() {
  const sheets = yield* Sheets
  yield* Effect.acquireRelease(
    Effect.sync(() =>
      new Phaser.Game({
        type: Phaser.WEBGL,
        width: VIEW.width * SCALE,
        height: VIEW.height * SCALE,
        pixelArt: true,
        backgroundColor: "#2b1a24",
        disableContextMenu: true,
        scale: { mode: Phaser.Scale.FIT, autoCenter: Phaser.Scale.CENTER_BOTH },
        scene: [new LoadScene(sheets), new ShopScene(), new LatteScene()],
      })
    ),
    (game) => Effect.sync(() => game.destroy(true)),
  )
  return yield* Effect.never
})

Effect.runFork(game.pipe(
  Effect.scoped,
  Effect.provide(Sheets.layer),
  Effect.tapCause((cause) => Effect.logError("The game could not start", cause)),
))
