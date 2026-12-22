/**
 * Top-down milk pour. The surface is a 2D incompressible fluid with sources and sinks:
 * a low spout lays white foam on top and pushes the surface apart, a high spout
 * plunges through and drags the surface under, which is what cuts the point of a heart.
 */

export const N = 128
const RIM = 0.98
const CELL = 2 / N
const PRESSURE_ITERATIONS = 24

const POUR_SECONDS = 9
const SPOUT_RADIUS = 0.085
const FOAM_SPREAD = 15
const PLUNGE_PULL = 6
const PLUNGE_WIDTH = 1.05
const PLUNGE_CUT = 3
const MAX_SPOUT_SPEED = 2.5
/** A fresh stream breaks the surface and drags a ring of crema up around itself. */
const BREAK_SECONDS = 0.15
const BREAK_RADIUS = 2.3
const SPOUT_PUSH = 1.6
const DRAG = 14
const DAMPING = 3
const EDGE_TENSION = 4
/** Anything smaller is nothing. Left alone, values decay into denormals, which CPUs handle very slowly. */
const TRACE = 1e-6

/** Cup coordinates run from -1 to 1, y pointing down the screen. */
export interface Pour {
  readonly x: number
  readonly y: number
  /** 0 is touching the surface, 1 is lifted high. */
  readonly height: number
  /** 0 is closed, 1 is a full stream. */
  readonly flow: number
}

export type Pattern = "plain" | "blob" | "heart" | "tulip"
export const STARS = ["none", "bronze", "silver", "gold", "diamond"] as const
export type Star = (typeof STARS)[number]

export interface Score {
  readonly pattern: Pattern
  readonly star: Star
  readonly shape: number
  readonly symmetry: number
  readonly centering: number
  readonly total: number
}

const clamp = (v: number, low: number, high: number) => Math.min(high, Math.max(low, v))
const remap = (v: number, from: number, to: number) => clamp((v - from) / (to - from), 0, 1)
const coord = (i: number) => (i + 0.5) * CELL - 1

const INSIDE = Uint8Array.from({ length: N * N }, (_, i) =>
  Math.hypot(coord(i % N), coord(Math.floor(i / N))) < RIM ? 1 : 0)
const CELLS = INSIDE.reduce((sum, v) => sum + v, 0)

/**
 * Each cell followed by its four neighbours, where a neighbour beyond the rim is the cell itself.
 * Checkerboard order keeps the pressure solve symmetric.
 */
const STENCIL = Int32Array.from(
  [0, 1].flatMap((parity) =>
    Array.from({ length: N * N }, (_, i) => i)
      .filter((i) => INSIDE[i] && ((i % N) + Math.floor(i / N)) % 2 === parity)
      .flatMap((i) => [i, ...[i - 1, i + 1, i - N, i + N].map((n) => (INSIDE[n] ? n : i))])
  ),
)

const sample = (f: Float32Array, x: number, y: number): number => {
  const cx = clamp(x, 0, N - 1.001)
  const cy = clamp(y, 0, N - 1.001)
  const i = cx | 0
  const j = cy | 0
  const fx = cx - i
  const fy = cy - j
  const a = j * N + i
  const top = f[a]! * (1 - fx) + f[a + 1]! * fx
  const bottom = f[a + N]! * (1 - fx) + f[a + N + 1]! * fx
  return top * (1 - fy) + bottom * fy
}

/** Classic heart curve stretched to the unit square, point at the bottom. */
const inHeart = (ux: number, uy: number): boolean => {
  const x = (ux * 2 - 1) * 1.139
  const y = 1.236 - uy * 2.236
  return (x * x + y * y - 1) ** 3 - x * x * y ** 3 <= 0
}

export class Cup {
  private u = new Float32Array(N * N)
  private v = new Float32Array(N * N)
  private nextU = new Float32Array(N * N)
  private nextV = new Float32Array(N * N)
  private milk = new Float32Array(N * N)
  private nextMilk = new Float32Array(N * N)
  private readonly pressure = new Float32Array(N * N)
  private readonly source = new Float32Array(N * N)
  private readonly rhs = new Float32Array(N * N)
  private spout: { x: number; y: number; age: number } | undefined
  private poured = 0

  /** How much of the milk has been poured, 0 to 1. */
  get fill() {
    return this.poured
  }

  get isFull() {
    return this.poured >= 1
  }

  /** Whiteness of a surface cell, or undefined outside the cup. */
  milkAt(i: number): number | undefined {
    return INSIDE[i] ? this.milk[i] : undefined
  }

  step(dt: number, pour: Pour) {
    const flow = this.isFull ? 0 : pour.flow
    this.poured = Math.min(1, this.poured + (flow * dt) / POUR_SECONDS)
    this.applySpout(dt, { ...pour, flow })
    this.project()
    this.advect(dt)
  }

  private applySpout(dt: number, pour: Pour) {
    const { u, v, milk, source } = this
    source.fill(0)
    const damping = Math.exp(-DAMPING * dt)
    for (let i = 0; i < u.length; i++) {
      u[i] = Math.abs(u[i]!) < TRACE ? 0 : u[i]! * damping
      v[i] = Math.abs(v[i]!) < TRACE ? 0 : v[i]! * damping
    }
    if (pour.flow <= 0) {
      this.spout = undefined
      return
    }
    const last = this.spout ?? { x: pour.x, y: pour.y, age: 0 }
    const breaking = last.age < BREAK_SECONDS && pour.height < 0.5
    this.spout = { x: pour.x, y: pour.y, age: last.age + dt }
    const moveX = clamp((pour.x - last.x) / dt, -MAX_SPOUT_SPEED, MAX_SPOUT_SPEED)
    const moveY = clamp((pour.y - last.y) / dt, -MAX_SPOUT_SPEED, MAX_SPOUT_SPEED)

    const low = Math.max(0, 1 - pour.height * 2) * pour.flow
    const high = Math.max(0, pour.height * 2 - 1) * pour.flow
    const grip = Math.min(1, DRAG * dt) * pour.flow
    const foam = 1 - Math.exp(-30 * low * dt)
    const cut = 1 - Math.exp(-PLUNGE_CUT * high * dt)
    const radius = SPOUT_RADIUS * (1 + high * (PLUNGE_WIDTH - 1))
    let net = 0
    for (let y = 0; y < N; y++) {
      for (let x = 0; x < N; x++) {
        const i = y * N + x
        if (!INSIDE[i]) continue
        const d = Math.hypot(coord(x) - pour.x, coord(y) - pour.y) / radius
        if (d > 2.5) continue
        const k = Math.exp(-d * d)
        source[i] = k * (low * FOAM_SPREAD - high * PLUNGE_PULL)
        net += source[i]!
        u[i]! += (moveX - u[i]!) * k * grip
        v[i]! += (moveY - v[i]!) * k * grip + low * SPOUT_PUSH * k * dt
        if (d < 1) milk[i]! += (1 - milk[i]!) * foam
        if (breaking && d >= 1 && d < BREAK_RADIUS) milk[i] = 0
        if (d < 0.35) milk[i]! *= 1 - cut
      }
    }
    const balance = net / CELLS
    for (let i = 0; i < source.length; i++) if (INSIDE[i]) source[i]! -= balance
  }

  /** Makes the velocity's divergence match `source`, with no flow through the rim. */
  private project() {
    const { u, v, pressure: p, source, rhs } = this
    const half = 0.5 / CELL
    for (let y = 1; y < N - 1; y++) {
      for (let x = 1; x < N - 1; x++) {
        const i = y * N + x
        if (!INSIDE[i]) continue
        rhs[i] = ((u[i + 1]! - u[i - 1]! + v[i + N]! - v[i - N]!) * half - source[i]!) * CELL * CELL
      }
    }
    for (let pass = 0; pass < PRESSURE_ITERATIONS; pass++) {
      for (let n = 0; n < STENCIL.length; n += 5) {
        const i = STENCIL[n]!
        const sum = p[STENCIL[n + 1]!]! + p[STENCIL[n + 2]!]! + p[STENCIL[n + 3]!]! + p[STENCIL[n + 4]!]!
        p[i]! += 1.7 * ((sum - rhs[i]!) * 0.25 - p[i]!)
      }
    }
    for (let y = 1; y < N - 1; y++) {
      for (let x = 1; x < N - 1; x++) {
        const i = y * N + x
        if (!INSIDE[i]) continue
        const here = p[i]!
        u[i]! -= ((INSIDE[i + 1] ? p[i + 1]! : here) - (INSIDE[i - 1] ? p[i - 1]! : here)) * half
        v[i]! -= ((INSIDE[i + N] ? p[i + N]! : here) - (INSIDE[i - N] ? p[i - N]! : here)) * half
      }
    }
  }

  private advect(dt: number) {
    const { u, v, milk, nextU, nextV, nextMilk } = this
    const scale = dt / CELL
    const sharpen = EDGE_TENSION * dt
    for (let y = 0; y < N; y++) {
      for (let x = 0; x < N; x++) {
        const i = y * N + x
        if (!INSIDE[i]) continue
        const midX = x - 0.5 * scale * u[i]!
        const midY = y - 0.5 * scale * v[i]!
        const backX = x - scale * sample(u, midX, midY)
        const backY = y - scale * sample(v, midX, midY)
        nextU[i] = sample(u, backX, backY)
        nextV[i] = sample(v, backX, backY)
        const m = sample(milk, backX, backY)
        nextMilk[i] = m < TRACE ? 0 : Math.min(1, m + sharpen * m * (1 - m) * (2 * m - 1))
      }
    }
    ;[this.u, this.nextU] = [nextU, u]
    ;[this.v, this.nextV] = [nextV, v]
    ;[this.milk, this.nextMilk] = [nextMilk, milk]
  }

  score(): Score {
    const white = (x: number, y: number) => x >= 0 && x < N && this.milk[y * N + x]! > 0.5
    let area = 0
    let sumX = 0
    let sumY = 0
    let [x0, x1, y0, y1] = [N, 0, N, 0]
    for (let y = 0; y < N; y++) {
      for (let x = 0; x < N; x++) {
        if (!white(x, y)) continue
        area++
        sumX += x
        sumY += y
        x0 = Math.min(x0, x)
        x1 = Math.max(x1, x)
        y0 = Math.min(y0, y)
        y1 = Math.max(y1, y)
      }
    }
    if (area < 150) return { pattern: "plain", star: "none", shape: 0, symmetry: 0, centering: 0, total: 0 }
    const meanX = sumX / area
    const meanY = sumY / area

    let mirrored = 0
    let both = 0
    let either = 0
    for (let y = y0; y <= y1; y++) {
      const row: Array<number> = []
      for (let x = x0; x <= x1; x++) if (white(x, y)) row.push(x)
      for (let x = x0; x <= x1; x++) {
        const isWhite = white(x, y)
        if (isWhite && white(Math.round(2 * meanX - x), y)) mirrored++
        const enclosed = row.length > 6 && x >= row[0]! && x <= row.at(-1)! && y > y0 + (y1 - y0) / 4
        const drawn = isWhite || enclosed
        const ideal = inHeart((x - x0) / Math.max(1, x1 - x0), (y - y0) / Math.max(1, y1 - y0))
        if (drawn && ideal) both++
        if (drawn || ideal) either++
      }
    }
    const symmetry = remap(mirrored / area, 0.75, 0.97)
    const aspect = (x1 - x0) / Math.max(1, y1 - y0)
    const heartness = remap(both / either, 0.76, 0.89) * remap(aspect, 0.35, 0.7)
    const centering = 1 - remap(Math.hypot(meanX * CELL - 1, meanY * CELL - 1), 0.08, 0.45)

    // Pulling through joins the layers in the middle, so count the leaves on each side.
    const leaves = (from: number, to: number) => {
      let most = 0
      for (let x = from; x < to; x++) {
        let count = 0
        for (let y = y0; y <= y1; y++) if (white(x, y) && (y === y0 || !white(x, y - 1))) count++
        most = Math.max(most, count)
      }
      return most
    }
    const edge = Math.floor((x1 - x0) / 8)
    const layers = Math.min(leaves(x0, Math.round(meanX) - edge), leaves(Math.round(meanX) + edge, x1 + 1))
    const pattern: Pattern = layers >= 2 ? "tulip" : heartness < 0.3 ? "blob" : "heart"
    const shape = pattern === "tulip" ? remap(layers, 0.5, 3) : heartness

    const size = remap(area / (N * N), 0.04, 0.12)
    const total = (0.55 * shape + 0.25 * symmetry + 0.2 * centering) * size * (0.6 + 0.4 * remap(this.fill, 0.5, 0.9))
    return { pattern, star: starFor(pattern, total), shape, symmetry, centering, total }
  }
}

const starFor = (pattern: Pattern, total: number): Star => {
  if (pattern === "blob") return total > 0.3 ? "bronze" : "none"
  if (total >= 0.88) return "diamond"
  if (total >= 0.72) return "gold"
  return total >= 0.5 ? "silver" : "bronze"
}
