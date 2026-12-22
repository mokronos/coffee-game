/** Plays the game in Chrome with real input: `bun scripts/playtest.ts <url> <screenshot folder>` */
import { chromium } from "playwright-core"

const [url, folder] = process.argv.slice(2)
if (!url || !folder) throw new Error("usage: playtest.ts <url> <folder>")

const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=vulkan", "--enable-gpu", "--ignore-gpu-blocklist"] })
const page = await browser.newPage({ viewport: { width: 1440, height: 810 } })
const problems: Array<string> = []
page.on("pageerror", (error) => problems.push(String(error)))
page.on("console", (message) => {
  if (message.type() === "error") problems.push(message.text())
})
const { keyboard, mouse } = page
const wait = (ms: number) => page.waitForTimeout(ms)
const shot = (name: string) => page.screenshot({ path: `${folder}/${name}.png` })
const hold = async (key: string, ms: number) => {
  await keyboard.down(key)
  await wait(ms)
  await keyboard.up(key)
}
/** Cup coordinates to page pixels: the view is 480x270 shown at 3x, the cup is 128 wide. */
const move = (x: number, y: number) => mouse.move(720 + x * 192, 405 + y * 192)
const fps = () =>
  page.evaluate(() =>
    new Promise<number>((resolve) => {
      let frames = 0
      const start = performance.now()
      requestAnimationFrame(function tick(now) {
        frames++
        if (now - start < 1000) requestAnimationFrame(tick)
        else resolve(Math.round((frames * 1000) / (now - start)))
      })
    })
  )

await page.goto(url)
await wait(1500)
await shot("shop")
console.log("shop fps", await fps())
await hold("a", 300)
await hold("w", 500)
await shot("walk")
await keyboard.press("e")
await wait(400)

await move(0.3, 0)
await keyboard.down("Space")
await wait(300)
await mouse.down()
const mixing = Date.now()
const mixFps = fps()
while (Date.now() - mixing < 4200) {
  const a = (Date.now() - mixing) / 330
  await move(0.3 * Math.cos(a), 0.3 * Math.sin(a))
  await wait(16)
}
console.log("pour fps", await mixFps)
await shot("mix")
await mouse.up()
await keyboard.up("Space")
for (const y of [0.3, -0.05, -0.42]) {
  await move(0, y)
  await wait(400)
  await mouse.down()
  await wait(1050)
  await mouse.up()
}
await shot("layers")
await keyboard.down("Space")
await move(0, -0.65)
await wait(400)
await mouse.down()
for (let i = 0; i <= 45; i++) {
  await move(0, -0.65 + (1.45 * i) / 45)
  await wait(16)
}
await mouse.up()
await keyboard.up("Space")
await wait(800)
await keyboard.press("e")
await wait(300)
await shot("result")
await keyboard.press("Escape")
await wait(400)
await shot("back")
console.log(problems.length ? problems.join("\n") : "no errors")
await browser.close()
