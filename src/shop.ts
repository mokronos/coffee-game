import Phaser from "phaser"
import { coins, frame, text, VIEW } from "./ui.ts"

const SPEED = 85
const BODY = { width: 12, height: 5 }

/** Things the player cannot walk through: left, top, right, bottom. */
const WALLS = [
  [0, 0, 480, 92],
  [68, 78, 268, 118],
  [380, 88, 422, 112],
  [24, 196, 134, 236],
  [338, 188, 362, 200],
  [368, 186, 392, 200],
  [0, 268, 480, 270],
] as const
const MACHINE = { x: 110, y: 88 }

const blocked = (x: number, y: number) => {
  const half = BODY.width / 2
  return x < half || x > VIEW.width - half ||
    WALLS.some(([l, t, r, b]) => x + half > l && x - half < r && y > t && y - BODY.height < b)
}

export class ShopScene extends Phaser.Scene {
  private at = { x: 130, y: 140 }
  private player!: Phaser.GameObjects.Sprite
  private prompt!: Phaser.GameObjects.Text
  private keys!: Record<"W" | "A" | "S" | "D" | "UP" | "LEFT" | "DOWN" | "RIGHT", Phaser.Input.Keyboard.Key>

  constructor() {
    super("shop")
  }

  create() {
    frame(this)
    this.add.image(0, 0, "room").setOrigin(0)
    const place = (sheet: string, animation: string, x: number, y: number) =>
      this.add.sprite(x, y, sheet).setOrigin(0.5, 1).setDepth(y).play(`${sheet}/${animation}`)
    place("espresso_machine", "brew", MACHINE.x, MACHINE.y)
    place("roaster", "roast", 400, 116)
    place("cafe_corner", "idle", 366, 206)
    place("coffee_plant", "sway", 50, 222)
    place("coffee_plant", "sway", 79, 226)
    place("coffee_plant", "sway", 108, 222)
    this.player = place("barista", "idle", this.at.x, this.at.y)
    text(this, 474, 4, 14, `Coins: ${coins(this)}`).setOrigin(1, 0).setDepth(1000)
    this.prompt = text(this, 7, 249, 14).setDepth(1000)
    this.keys = this.input.keyboard!.addKeys("W,A,S,D,UP,LEFT,DOWN,RIGHT") as typeof this.keys
    this.input.keyboard!.on("keydown-E", () => {
      if (this.atMachine) this.scene.start("latte")
    })
  }

  override update(_time: number, delta: number) {
    const { W, A, S, D, UP, LEFT, DOWN, RIGHT } = this.keys
    const x = Number(D.isDown || RIGHT.isDown) - Number(A.isDown || LEFT.isDown)
    const y = Number(S.isDown || DOWN.isDown) - Number(W.isDown || UP.isDown)
    const step = (SPEED * delta) / 1000 / (Math.hypot(x, y) || 1)
    if (!blocked(this.at.x + x * step, this.at.y)) this.at.x += x * step
    if (!blocked(this.at.x, this.at.y + y * step)) this.at.y += y * step
    const animation = x > 0 ? "walk_right" : x < 0 ? "walk_left" : y > 0 ? "walk_down" : y < 0 ? "walk_up" : "idle"
    this.player.play(`barista/${animation}`, true)
    this.player.setPosition(Math.round(this.at.x), Math.round(this.at.y)).setDepth(this.at.y)

    this.prompt.setText(this.atMachine ? "Press E to pour a latte" : "WASD or arrow keys to walk")
  }

  private get atMachine() {
    return Math.hypot(this.at.x - MACHINE.x, this.at.y - 122) < 36
  }
}
