//! Top-down milk pour. The surface is a 2D incompressible fluid with sources and sinks:
//! a low spout lays white foam on top and pushes the surface apart, a high spout
//! plunges through and drags the surface under, which is what cuts the point of a heart.

pub const N: usize = 128;
const RIM: f32 = 0.98;
const CELL: f32 = 2.0 / N as f32;
const PRESSURE_ITERATIONS: usize = 24;

pub const POUR_SECONDS: f32 = 9.0;
const SPOUT_RADIUS: f32 = 0.085;
const FOAM_SPREAD: f32 = 15.0;
const PLUNGE_PULL: f32 = 6.0;
const PLUNGE_WIDTH: f32 = 1.05;
const PLUNGE_CUT: f32 = 3.0;
const MAX_SPOUT_SPEED: f32 = 2.5;
/// A fresh stream breaks the surface and drags a ring of crema up around itself.
const BREAK_SECONDS: f32 = 0.15;
const BREAK_RADIUS: f32 = 2.3;
const SPOUT_PUSH: f32 = 1.6;
const DRAG: f32 = 14.0;
const DAMPING: f32 = 3.0;
const EDGE_TENSION: f32 = 4.0;

/// Cup coordinates run from -1 to 1, y pointing down the screen.
#[derive(Clone, Copy, Default)]
pub struct Pour {
    pub x: f32,
    pub y: f32,
    /// 0 is touching the surface, 1 is lifted high.
    pub height: f32,
    /// 0 is closed, 1 is a full stream.
    pub flow: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Plain,
    Blob,
    Heart,
    Tulip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Star {
    None,
    Bronze,
    Silver,
    Gold,
    Diamond,
}

#[derive(Clone, Copy, Debug)]
pub struct Score {
    pub pattern: Pattern,
    pub star: Star,
    pub shape: f32,
    pub symmetry: f32,
    pub centering: f32,
    pub total: f32,
}

pub struct Cup {
    u: Vec<f32>,
    v: Vec<f32>,
    pressure: Vec<f32>,
    source: Vec<f32>,
    scratch: Vec<f32>,
    inside: Vec<bool>,
    milk: Vec<f32>,
    last_spout: Option<(f32, f32)>,
    pour_age: f32,
    fill: f32,
}

fn at(x: usize, y: usize) -> usize {
    y * N + x
}

fn coord(i: usize) -> f32 {
    (i as f32 + 0.5) * CELL - 1.0
}

fn sample(field: &[f32], x: f32, y: f32) -> f32 {
    let x = x.clamp(0.0, (N - 1) as f32 - 0.001);
    let y = y.clamp(0.0, (N - 1) as f32 - 0.001);
    let (i, j) = (x as usize, y as usize);
    let (fx, fy) = (x - i as f32, y - j as f32);
    let top = field[at(i, j)] * (1.0 - fx) + field[at(i + 1, j)] * fx;
    let bottom = field[at(i, j + 1)] * (1.0 - fx) + field[at(i + 1, j + 1)] * fx;
    top * (1.0 - fy) + bottom * fy
}

impl Default for Cup {
    fn default() -> Self {
        let inside = (0..N * N)
            .map(|i| coord(i % N).hypot(coord(i / N)) < RIM)
            .collect();
        let zero = || vec![0.0; N * N];
        Self {
            u: zero(),
            v: zero(),
            pressure: zero(),
            source: zero(),
            scratch: zero(),
            inside,
            milk: zero(),
            last_spout: None,
            pour_age: 0.0,
            fill: 0.0,
        }
    }
}

impl Cup {
    /// How much of the milk has been poured, 0 to 1.
    pub fn fill(&self) -> f32 {
        self.fill
    }

    pub fn is_full(&self) -> bool {
        self.fill >= 1.0
    }

    /// Whiteness of a surface cell, or `None` outside the cup.
    pub fn milk(&self, x: usize, y: usize) -> Option<f32> {
        self.inside[at(x, y)].then(|| self.milk[at(x, y)])
    }

    pub fn step(&mut self, dt: f32, pour: Pour) {
        let flow = if self.is_full() { 0.0 } else { pour.flow };
        self.fill = (self.fill + flow * dt / POUR_SECONDS).min(1.0);
        self.apply_spout(dt, Pour { flow, ..pour });
        self.project();
        self.advect(dt);
    }

    fn apply_spout(&mut self, dt: f32, pour: Pour) {
        self.source.fill(0.0);
        let damping = (-DAMPING * dt).exp();
        self.u.iter_mut().chain(&mut self.v).for_each(|c| *c *= damping);
        if pour.flow <= 0.0 {
            self.last_spout = None;
            self.pour_age = 0.0;
            return;
        }
        let (px, py) = self.last_spout.unwrap_or((pour.x, pour.y));
        self.last_spout = Some((pour.x, pour.y));
        let breaking = self.pour_age < BREAK_SECONDS && pour.height < 0.5;
        self.pour_age += dt;
        let limit = |v: f32| v.clamp(-MAX_SPOUT_SPEED, MAX_SPOUT_SPEED);
        let (move_x, move_y) = (limit((pour.x - px) / dt), limit((pour.y - py) / dt));

        let low = (1.0 - pour.height * 2.0).max(0.0) * pour.flow;
        let high = (pour.height * 2.0 - 1.0).max(0.0) * pour.flow;
        let grip = (DRAG * dt).min(1.0) * pour.flow;
        let foam = 1.0 - (-30.0 * low * dt).exp();
        let cut = 1.0 - (-PLUNGE_CUT * high * dt).exp();
        let radius = SPOUT_RADIUS * (1.0 + high * (PLUNGE_WIDTH - 1.0));
        let mut net = 0.0;
        let mut cells = 0;
        for y in 0..N {
            for x in 0..N {
                let i = at(x, y);
                if !self.inside[i] {
                    continue;
                }
                cells += 1;
                let d = (coord(x) - pour.x).hypot(coord(y) - pour.y) / radius;
                if d > 2.5 {
                    continue;
                }
                let k = (-d * d).exp();
                self.source[i] = k * (low * FOAM_SPREAD - high * PLUNGE_PULL);
                net += self.source[i];
                self.u[i] += (move_x - self.u[i]) * k * grip;
                self.v[i] += (move_y - self.v[i]) * k * grip + low * SPOUT_PUSH * k * dt;
                if d < 1.0 {
                    self.milk[i] += (1.0 - self.milk[i]) * foam;
                }
                if breaking && (1.0..BREAK_RADIUS).contains(&d) {
                    self.milk[i] = 0.0;
                }
                if d < 0.35 {
                    self.milk[i] *= 1.0 - cut;
                }
            }
        }
        let balance = net / cells as f32;
        for (s, inside) in self.source.iter_mut().zip(&self.inside) {
            if *inside {
                *s -= balance;
            }
        }
    }

    /// Makes the velocity's divergence match `source`, with no flow through the rim.
    fn project(&mut self) {
        let half = 0.5 / CELL;
        let interior = |f: &mut dyn FnMut(usize)| {
            for y in 1..N - 1 {
                for x in 1..N - 1 {
                    f(at(x, y));
                }
            }
        };
        let checkerboard = |f: &mut dyn FnMut(usize)| {
            for parity in 0..2 {
                for y in 1..N - 1 {
                    for x in (1 + (y + parity) % 2..N - 1).step_by(2) {
                        f(at(x, y));
                    }
                }
            }
        };
        let (u, v, inside) = (&mut self.u, &mut self.v, &self.inside);
        interior(&mut |i| {
            if inside[i] {
                let div = (u[i + 1] - u[i - 1] + v[i + N] - v[i - N]) * half;
                self.scratch[i] = (div - self.source[i]) * CELL * CELL;
            }
        });
        let p = &mut self.pressure;
        for _ in 0..PRESSURE_ITERATIONS {
            checkerboard(&mut |i| {
                if !inside[i] {
                    return;
                }
                let mut sum = 0.0;
                for n in [i - 1, i + 1, i - N, i + N] {
                    sum += if inside[n] { p[n] } else { p[i] };
                }
                p[i] += 1.7 * ((sum - self.scratch[i]) * 0.25 - p[i]);
            });
        }
        interior(&mut |i| {
            if !inside[i] {
                return;
            }
            let near = |n: usize| if inside[n] { p[n] } else { p[i] };
            u[i] -= (near(i + 1) - near(i - 1)) * half;
            v[i] -= (near(i + N) - near(i - N)) * half;
        });
        for i in 0..N * N {
            if !inside[i] {
                u[i] = 0.0;
                v[i] = 0.0;
            }
        }
    }

    fn advect(&mut self, dt: f32) {
        let scale = dt / CELL;
        let (u, v) = (self.u.clone(), self.v.clone());
        let trace = |x: usize, y: usize| {
            let i = at(x, y);
            let mx = x as f32 - 0.5 * scale * u[i];
            let my = y as f32 - 0.5 * scale * v[i];
            (x as f32 - scale * sample(&u, mx, my), y as f32 - scale * sample(&v, mx, my))
        };
        let sharpen = EDGE_TENSION * dt;
        for y in 0..N {
            for x in 0..N {
                let i = at(x, y);
                if !self.inside[i] {
                    self.scratch[i] = 0.0;
                    continue;
                }
                let (bx, by) = trace(x, y);
                self.u[i] = sample(&u, bx, by);
                self.v[i] = sample(&v, bx, by);
                let m = sample(&self.milk, bx, by);
                self.scratch[i] = (m + sharpen * m * (1.0 - m) * (2.0 * m - 1.0)).clamp(0.0, 1.0);
            }
        }
        std::mem::swap(&mut self.milk, &mut self.scratch);
    }

    pub fn score(&self) -> Score {
        let white = |x: usize, y: usize| self.milk[at(x, y)] > 0.5;
        let cells = || (0..N * N).map(|i| (i % N, i / N)).filter(|&(x, y)| white(x, y));
        let area = cells().count();
        if area < 150 {
            return Score { pattern: Pattern::Plain, star: Star::None, shape: 0.0, symmetry: 0.0, centering: 0.0, total: 0.0 };
        }
        let mean_x = cells().map(|(x, _)| x as f32).sum::<f32>() / area as f32;
        let mean_y = cells().map(|(_, y)| y as f32).sum::<f32>() / area as f32;
        let (x0, x1) = (cells().map(|c| c.0).min().unwrap(), cells().map(|c| c.0).max().unwrap());
        let (y0, y1) = (cells().map(|c| c.1).min().unwrap(), cells().map(|c| c.1).max().unwrap());

        let mirrored = cells()
            .filter(|&(x, y)| {
                let m = (2.0 * mean_x - x as f32).round();
                m >= 0.0 && (m as usize) < N && white(m as usize, y)
            })
            .count();
        let symmetry = remap(mirrored as f32 / area as f32, 0.75, 0.97);

        // Fill each row between its outermost white cells, so layers count as one silhouette.
        let (mut both, mut either) = (0, 0);
        for y in y0..=y1 {
            let row: Vec<usize> = (x0..=x1).filter(|&x| white(x, y)).collect();
            for x in x0..=x1 {
                let drawn = row.first().is_some_and(|&a| a <= x) && row.last().is_some_and(|&b| b >= x) && (white(x, y) || row.len() > 6 && y > y0 + (y1 - y0) / 4);
                let ideal = in_heart(
                    (x - x0) as f32 / (x1 - x0).max(1) as f32,
                    (y - y0) as f32 / (y1 - y0).max(1) as f32,
                );
                both += (drawn && ideal) as usize;
                either += (drawn || ideal) as usize;
            }
        }
        let overlap = both as f32 / either as f32;
        let aspect = (x1 - x0) as f32 / (y1 - y0).max(1) as f32;
        let shape = remap(overlap, 0.76, 0.89) * remap(aspect, 0.35, 0.7);
        let centering = 1.0 - remap((mean_x * CELL - 1.0).hypot(mean_y * CELL - 1.0), 0.08, 0.45);

        // Pulling through joins the layers in the middle, so count the leaves on each side.
        let leaves = |columns: std::ops::Range<usize>| {
            columns
                .map(|x| (y0..=y1).filter(|&y| white(x, y) && (y == y0 || !white(x, y - 1))).count())
                .max()
                .unwrap_or(0)
        };
        let middle = (mean_x.round() as usize).clamp(x0, x1);
        let edge = (x1 - x0) / 8;
        let layers = leaves(x0..middle.saturating_sub(edge)).min(leaves(middle + edge..x1 + 1));
        let (pattern, shape) = match layers {
            2.. => (Pattern::Tulip, remap(layers as f32, 0.5, 3.0)),
            _ if shape < 0.3 => (Pattern::Blob, shape),
            _ => (Pattern::Heart, shape),
        };
        let size = remap(area as f32 / (N * N) as f32, 0.04, 0.12);
        let total = (0.55 * shape + 0.25 * symmetry + 0.2 * centering) * size * (0.6 + 0.4 * remap(self.fill, 0.5, 0.9));
        let star = match total {
            t if pattern == Pattern::Blob => if t > 0.3 { Star::Bronze } else { Star::None },
            t if t >= 0.88 => Star::Diamond,
            t if t >= 0.72 => Star::Gold,
            t if t >= 0.5 => Star::Silver,
            _ => Star::Bronze,
        };
        Score { pattern, star, shape, symmetry, centering, total }
    }
}

fn remap(value: f32, from: f32, to: f32) -> f32 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

/// Classic heart curve stretched to the unit square, point at the bottom.
fn in_heart(x: f32, y: f32) -> bool {
    let x = (x * 2.0 - 1.0) * 1.139;
    let y = 1.236 - y * 2.236;
    let a = x * x + y * y - 1.0;
    a * a * a - x * x * y * y * y <= 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn pour(cup: &mut Cup, seconds: f32, path: impl Fn(f32) -> Pour) {
        let steps = (seconds / DT) as usize;
        for i in 0..steps {
            cup.step(DT, path(i as f32 / steps as f32));
        }
    }

    fn base(cup: &mut Cup) {
        pour(cup, 3.5, |t| {
            let a = t * 12.0;
            Pour { x: 0.3 * a.cos(), y: 0.3 * a.sin(), height: 1.0, flow: 1.0 }
        });
    }

    fn settle(cup: &mut Cup) {
        pour(cup, 0.8, |_| Pour::default());
    }

    fn dump(cup: &Cup, name: &str) {
        let Ok(dir) = std::env::var("LATTE_DUMP") else { return };
        let mut out = format!("P5 {N} {N} 255\n").into_bytes();
        out.extend((0..N * N).map(|i| cup.milk(i % N, i / N).map_or(60, |m| 90 + (m * 165.0) as u8)));
        std::fs::write(format!("{dir}/{name}.pgm"), out).unwrap();
        println!("{name}: {:?} fill {:.2}", cup.score(), cup.fill());
    }

    fn strike(cup: &mut Cup, from: f32, to: f32) {
        pour(cup, 0.3, |_| Pour::default());
        pour(cup, 0.9, |t| Pour { x: 0.0, y: from + (to - from) * t, height: 1.0, flow: 0.7 });
    }

    #[test]
    fn high_pour_leaves_the_crema_brown() {
        let mut cup = Cup::default();
        base(&mut cup);
        dump(&cup, "base");
        assert_eq!(cup.score().pattern, Pattern::Plain);
    }

    #[test]
    fn low_pour_then_strike_through_makes_a_heart() {
        let mut cup = Cup::default();
        base(&mut cup);
        pour(&mut cup, 4.6, |_| Pour { x: 0.0, y: -0.1, height: 0.0, flow: 1.0 });
        dump(&cup, "heart_before_strike");
        strike(&mut cup, -0.65, 0.7);
        settle(&mut cup);
        dump(&cup, "heart");
        let score = cup.score();
        assert_eq!(score.pattern, Pattern::Heart);
        assert!(score.star >= Star::Gold, "{score:?}");
    }

    #[test]
    fn low_pour_without_a_strike_is_only_a_blob() {
        let mut cup = Cup::default();
        base(&mut cup);
        pour(&mut cup, 5.0, |_| Pour { x: 0.0, y: -0.1, height: 0.0, flow: 1.0 });
        settle(&mut cup);
        dump(&cup, "blob");
        assert!(cup.score().star <= Star::Bronze, "{:?}", cup.score());
    }

    #[test]
    fn stacked_pours_make_a_tulip() {
        let mut cup = Cup::default();
        base(&mut cup);
        for y in [0.3, -0.05, -0.42] {
            pour(&mut cup, 1.1, |_| Pour { x: 0.0, y, height: 0.0, flow: 1.0 });
            pour(&mut cup, 0.4, |_| Pour::default());
        }
        strike(&mut cup, -0.65, 0.8);
        settle(&mut cup);
        dump(&cup, "tulip");
        let score = cup.score();
        assert_eq!(score.pattern, Pattern::Tulip);
        assert!(score.star >= Star::Gold, "{score:?}");
    }

    #[test]
    fn stays_finite_under_frantic_input() {
        let mut cup = Cup::default();
        pour(&mut cup, 10.0, |t| Pour {
            x: (t * 900.0).sin(),
            y: (t * 700.0).cos(),
            height: (t * 50.0).sin().abs(),
            flow: 1.0,
        });
        assert!((0..N * N).all(|i| cup.milk(i % N, i / N).is_none_or(|m| (0.0..=1.0).contains(&m))));
        assert!(cup.is_full());
    }
}
