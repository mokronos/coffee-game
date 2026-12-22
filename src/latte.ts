import Phaser from "phaser"
import { Cup, N, type Pattern, type Score, type Star, STARS } from "./sim/latte.ts"
import { earn, frame, text, VIEW } from "./ui.ts"

const STEP = 1 / 60
const LIFT = 26
const LIFT_SPEED = 5
const BASE_PRICE = 4
const CENTER = { x: VIEW.width / 2, y: VIEW.height / 2 }
const BAR = { x: 457, y: 68, width: 8, height: 134 }

const BONUS: Record<Star, number> = { none: 1, bronze: 1.25, silver: 1.75, gold: 2.5, diamond: 4 }
const NAMES: Record<Pattern, string> = { plain: "latte", blob: "milk blob", heart: "heart", tulip: "tulip" }

const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]
const CREMA = [0x5a2a17, 0x7a3f1f, 0x98572a, 0xa96835]
const FOAM = [0xcf8f4f, 0xe3b980, 0xf6e0ba, 0xfffaea]

/** Milk shades from bare crema to pure foam; the crema itself lightens as milk mixes in. */
const shade = (milk: number, fill: number, x: number, y: number): number => {
  const dither = BAYER[(y % 4) * 4 + (x % 4)]! / 16
  return milk < 0.2
    ? CREMA[Math.min(3, Math.floor(fill * 7 + dither * 0.8))]!
    : FOAM[Math.min(3, Math.floor(((milk - 0.2) / 0.65) * 3 + dither * 0.5))]!
}

const describe = ({ star, pattern }: Score) =>
  star === "none" ? "Plain latte" : `${star[0]!.toUpperCase()}${star.slice(1)} star ${NAMES[pattern]}`

const hintFor = (fill: number) => {
  if (fill < 0.35) return "Lift the pitcher and pour in circles to mix the milk in."
  if (fill < 0.85) return "Now get low. Pour in one spot for a heart, or in short stacked pours for a tulip."
  return fill < 1 ? "Lift again and pull straight down through the middle." : "The cup is full. Press E to serve!"
}

export class LatteScene extends Phaser.Scene {
  private cup = new Cup()
  private served = false
  private height = 0
  private behind = 0
  private surface!: Phaser.Textures.CanvasTexture
  private pixels!: ImageData
  private pitcher!: Phaser.GameObjects.Image
  private stream!: Phaser.GameObjects.Rectangle
  private milkBar!: Phaser.GameObjects.Rectangle
  private hint!: Phaser.GameObjects.Text
  private space!: Phaser.Input.Keyboard.Key

  constructor() {
    super("latte")
  }

  create() {
    frame(this)
    this.cup = new Cup()
    this.served = false
    this.height = 0
    this.behind = 0
    this.input.setDefaultCursor("none")
    this.events.once(Phaser.Scenes.Events.SHUTDOWN, () => {
      this.input.setDefaultCursor("default")
      this.textures.remove("surface")
    })

    this.surface = this.textures.createCanvas("surface", N, N)!
    this.pixels = this.surface.context.createImageData(N, N)
    this.add.image(0, 0, "table_top").setOrigin(0)
    this.add.image(CENTER.x, CENTER.y, "cup_top")
    this.add.image(CENTER.x, CENTER.y, "surface")
    this.stream = this.add.rectangle(0, 0, 4, 4, 0xfffaea).setOrigin(0.5, 1)
    this.pitcher = this.add.image(0, 0, "pitcher").setOrigin(0.5, 1)
    this.add.rectangle(BAR.x, BAR.y, BAR.width, BAR.height, 0x4a2114).setOrigin(0.5, 0).setStrokeStyle(1, 0x2b1a24)
    this.milkBar = this.add.rectangle(BAR.x, BAR.y + BAR.height, BAR.width - 1, 1, 0xfffaea).setOrigin(0.5, 1)
    this.hint = text(this, 7, 6, 13).setWordWrapWidth(125)
    text(this, 7, 208, 12, "Left mouse: pour\nSpace or right mouse: lift\nE: serve    R: new cup\nEsc: back to shop")

    const keyboard = this.input.keyboard!
    this.space = keyboard.addKey("SPACE")
    keyboard.on("keydown-ESC", () => this.scene.start("shop"))
    keyboard.on("keydown-R", () => this.scene.restart())
    keyboard.on("keydown-E", () => this.serve())
  }

  override update(_time: number, delta: number) {
    const pointer = this.input.activePointer
    const x = (pointer.worldX - CENTER.x) / (N / 2)
    const y = (pointer.worldY - CENTER.y) / (N / 2)
    const lifted = this.space.isDown || pointer.rightButtonDown()
    const pouring = pointer.leftButtonDown() && Math.hypot(x, y) < 0.95 && !this.served

    this.behind = Math.min(this.behind + delta / 1000, STEP * 4)
    for (; this.behind >= STEP; this.behind -= STEP) {
      this.height += Phaser.Math.Clamp(Number(lifted) - this.height, -LIFT_SPEED * STEP, LIFT_SPEED * STEP)
      if (!this.served) {
        this.cup.step(STEP, { x, y, height: this.height, flow: pouring ? 1 - 0.3 * this.height : 0 })
      }
    }

    const spot = { x: Math.round(pointer.worldX), y: Math.round(pointer.worldY) }
    const drop = Math.round(3 + LIFT * this.height)
    this.pitcher.setPosition(spot.x, spot.y - drop + 2).setVisible(!this.served)
    this.stream.setPosition(spot.x, spot.y).setSize(4 - Math.round(2 * this.height), drop + 1)
      .setVisible(pouring && !this.cup.isFull)
    this.milkBar.setSize(BAR.width - 1, Math.max(1, BAR.height * this.cup.fill))
    this.hint.setText(this.served ? "" : hintFor(this.cup.fill))
    this.paint()
  }

  private paint() {
    const { fill } = this.cup
    const level = 0.9 + 0.1 * fill
    const { data } = this.pixels
    for (let i = 0; i < N * N; i++) {
      const milk = this.cup.milkAt(i)
      if (milk === undefined) continue
      const x = i % N
      const y = Math.floor(i / N)
      const radius = Math.hypot((x + 0.5) / (N / 2) - 1, (y + 0.5) / (N / 2) - 1)
      const color = radius > level ? 0xd0a184 : radius > level - 0.035 ? 0x4a2114 : shade(milk, fill, x, y)
      data[i * 4] = color >> 16
      data[i * 4 + 1] = (color >> 8) & 0xff
      data[i * 4 + 2] = color & 0xff
      data[i * 4 + 3] = 0xff
    }
    this.surface.context.putImageData(this.pixels, 0, 0)
    this.surface.refresh()
  }

  private serve() {
    if (this.served || this.cup.fill < 0.3) return
    this.served = true
    const score = this.cup.score()
    const earned = Math.floor(BASE_PRICE * BONUS[score.star])
    earn(this, earned)
    const percent = (v: number) => `${Math.round(v * 100)}%`
    this.add.rectangle(7, 6, 124, 132, 0x6b3a2e).setOrigin(0).setStrokeStyle(2, 0x2b1a24)
    text(this, 14, 10, 17, describe(score)).setWordWrapWidth(112)
    text(this, 14, 44, 14, `+${earned} coins`)
    text(this, 14, 62, 12, [
      `Shape ${percent(score.shape)}`,
      `Symmetry ${percent(score.symmetry)}`,
      `Centering ${percent(score.centering)}`,
      "",
      "R: pour another",
    ].join("\n"))
    if (score.star !== "none") {
      this.add.image(CENTER.x + 78, CENTER.y - 78, "stars", STARS.indexOf(score.star) - 1).setScale(3)
    }
  }
}
