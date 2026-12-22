import { expect, test } from "vitest"
import { Cup, N, type Pour, STARS } from "./latte.ts"

const DT = 1 / 60
const REST: Pour = { x: 0, y: 0, height: 0, flow: 0 }

const pour = (cup: Cup, seconds: number, path: (t: number) => Pour) => {
  const steps = Math.floor(seconds / DT)
  for (let i = 0; i < steps; i++) cup.step(DT, path(i / steps))
}

const mixed = () => {
  const cup = new Cup()
  pour(cup, 3.5, (t) => ({ x: 0.3 * Math.cos(t * 12), y: 0.3 * Math.sin(t * 12), height: 1, flow: 1 }))
  return cup
}

const strike = (cup: Cup, from: number, to: number) => {
  pour(cup, 0.3, () => REST)
  pour(cup, 0.9, (t) => ({ x: 0, y: from + (to - from) * t, height: 1, flow: 0.7 }))
  pour(cup, 0.8, () => REST)
}

const rank = (cup: Cup) => STARS.indexOf(cup.score().star)

test("a high pour leaves the crema brown", () => {
  expect(mixed().score().pattern).toBe("plain")
})

test("a low pour then a strike through makes a heart", () => {
  const cup = mixed()
  pour(cup, 4.6, () => ({ x: 0, y: -0.1, height: 0, flow: 1 }))
  strike(cup, -0.65, 0.7)
  expect(cup.score().pattern).toBe("heart")
  expect(rank(cup)).toBeGreaterThanOrEqual(STARS.indexOf("gold"))
})

test("a low pour without a strike is only a blob", () => {
  const cup = mixed()
  pour(cup, 5, () => ({ x: 0, y: -0.1, height: 0, flow: 1 }))
  pour(cup, 0.8, () => REST)
  expect(rank(cup)).toBeLessThanOrEqual(STARS.indexOf("bronze"))
})

test("stacked pours make a tulip", () => {
  const cup = mixed()
  for (const y of [0.3, -0.05, -0.42]) {
    pour(cup, 1.1, () => ({ x: 0, y, height: 0, flow: 1 }))
    pour(cup, 0.4, () => REST)
  }
  strike(cup, -0.65, 0.8)
  expect(cup.score().pattern).toBe("tulip")
  expect(rank(cup)).toBeGreaterThanOrEqual(STARS.indexOf("gold"))
})

test("stays finite under frantic input", () => {
  const cup = new Cup()
  pour(cup, 10, (t) => ({ x: Math.sin(t * 900), y: Math.cos(t * 700), height: Math.abs(Math.sin(t * 50)), flow: 1 }))
  expect(cup.isFull).toBe(true)
  const milk = Array.from({ length: N * N }, (_, i) => cup.milkAt(i) ?? 0)
  expect(milk.every((m) => m >= 0 && m <= 1)).toBe(true)
}, 20_000)
