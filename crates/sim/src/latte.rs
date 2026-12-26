//! Top-down milk pour. The surface is a 2D incompressible fluid with sources and sinks:
//! a low spout lays white foam on top and pushes the surface apart, a high spout
//! plunges through and drags the surface under, which is what cuts the point of a heart.

pub const N: usize = 128;
const RIM: f32 = 0.98;
const CELL: f32 = 2.0 / N as f32;
const PRESSURE_ITERATIONS: usize = 24;

/// Milk per second as a share of the cup: while it only mixes in, and once the picture begins.
const FILL_MIXING: f32 = 0.13;
const FILL_DRAWING: f32 = 0.062;
/// Below this the milk falls so far that it dives through the coffee, however low the jug is held.
pub const DRAWING_FROM: f32 = 0.5;
const SPOUT_RADIUS: f32 = 0.085;
const FOAM_SPREAD: f32 = 15.0;
const PLUNGE_PULL: f32 = 24.0;
const PLUNGE_WIDTH: f32 = 1.05;
const PLUNGE_CUT: f32 = 3.0;
/// A thin stream from high up drags less along than one that lies on the surface.
const PLUNGE_GRIP: f32 = 0.2;
const MAX_SPOUT_SPEED: f32 = 2.5;
/// A fresh stream breaks the surface and drags a ring of crema up around itself.
const BREAK_SECONDS: f32 = 0.15;
const BREAK_RADIUS: f32 = 2.3;
const SPOUT_PUSH: f32 = 1.6;
const DRAG: f32 = 14.0;
const DAMPING: f32 = 3.0;
const EDGE_TENSION: f32 = 4.0;
/// Milk with less foam than this looks pale, and with more it falls out of the jug in lumps.
const DRAWING_FOAM: (f32, f32) = (0.15, 0.45);

/// Cup coordinates run from -1 to 1, y pointing down the screen.
#[derive(Clone, Copy, Default, PartialEq)]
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
    Moon,
    Heart,
    Paw,
    Tulip,
    Rings,
    Flower,
    Leaf,
    Butterfly,
    Duck,
}

/// One movement of the jug while it pours.
#[derive(Clone, Copy)]
pub struct Stroke {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub seconds: f32,
    pub flow: f32,
    pub lifted: bool,
    /// Width and number of swings across the way.
    pub swing: (f32, f32),
}

const fn line(from: (f32, f32), to: (f32, f32), seconds: f32, flow: f32) -> Stroke {
    Stroke { from, to, seconds, flow, lifted: false, swing: (0.0, 0.0) }
}

const fn dot(x: f32, y: f32, seconds: f32) -> Stroke {
    line((x, y), (x, y), seconds, 1.0)
}

const fn cut(from: f32, to: f32, seconds: f32, flow: f32) -> Stroke {
    Stroke { lifted: true, ..line((0.0, from), (0.0, to), seconds, flow) }
}

const MOON: [Stroke; 1] = [dot(0.0, 0.0, 3.6)];
const HEART: [Stroke; 2] = [dot(0.0, -0.12, 4.4), cut(-0.72, 0.6, 1.6, 1.0)];
const PAW: [Stroke; 5] = [dot(0.0, 0.32, 2.0), dot(-0.5, -0.12, 0.8), dot(-0.19, -0.5, 0.8), dot(0.19, -0.5, 0.8), dot(0.5, -0.12, 0.8)];
const TULIP: [Stroke; 4] = [dot(0.0, 0.35, 1.4), dot(0.0, 0.0, 1.4), dot(0.0, -0.38, 1.2), cut(-0.7, 0.8, 0.8, 0.7)];
const RINGS: [Stroke; 4] = [dot(0.0, 0.0, 1.2); 4];
const FLOWER: [Stroke; 7] = [dot(0.0, 0.0, 1.5), dot(0.0, -0.58, 0.6), dot(0.5, -0.29, 0.6), dot(0.5, 0.29, 0.6), dot(0.0, 0.58, 0.6), dot(-0.5, 0.29, 0.6), dot(-0.5, -0.29, 0.6)];
const LEAF: [Stroke; 2] = [Stroke { swing: (0.55, 3.5), ..line((0.0, 0.55), (0.0, -0.6), 4.5, 0.4) }, cut(-0.75, 0.85, 0.5, 0.4)];
const BUTTERFLY: [Stroke; 5] = [dot(-0.42, -0.3, 1.5), dot(0.42, -0.3, 1.5), dot(-0.33, 0.35, 1.0), dot(0.33, 0.35, 1.0), cut(-0.75, 0.75, 0.7, 0.7)];
const DUCK: [Stroke; 3] = [line((0.25, 0.3), (-0.45, 0.1), 2.6, 0.8), line((0.2, 0.2), (0.25, -0.35), 1.4, 0.8), line((0.5, -0.33), (0.3, -0.33), 0.4, 0.5)];

const PAUSE: f32 = 0.3;

impl Pattern {
    pub const ALL: [Self; 9] = [Self::Moon, Self::Heart, Self::Paw, Self::Tulip, Self::Rings, Self::Flower, Self::Leaf, Self::Butterfly, Self::Duck];

    pub fn name(self) -> &'static str {
        ["moon", "heart", "paw", "tulip", "rings", "flower", "leaf", "butterfly", "duck"][self as usize]
    }

    /// The best star it can earn.
    pub fn most(self) -> Star {
        match self {
            Self::Moon => Star::Silver,
            Self::Heart | Self::Paw | Self::Rings => Star::Gold,
            _ => Star::Diamond,
        }
    }

    pub fn strokes(self) -> &'static [Stroke] {
        match self {
            Self::Moon => &MOON,
            Self::Heart => &HEART,
            Self::Paw => &PAW,
            Self::Tulip => &TULIP,
            Self::Rings => &RINGS,
            Self::Flower => &FLOWER,
            Self::Leaf => &LEAF,
            Self::Butterfly => &BUTTERFLY,
            Self::Duck => &DUCK,
        }
    }

    /// Where the jug is after so many seconds of drawing, or nothing once it is done.
    pub fn hand(self, time: f32) -> Option<Pour> {
        let mut start = 0.0;
        for stroke in self.strokes() {
            if time < start + stroke.seconds {
                let t = (time - start) / stroke.seconds;
                let (dx, dy) = (stroke.to.0 - stroke.from.0, stroke.to.1 - stroke.from.1);
                let length = dx.hypot(dy).max(1e-3);
                let (width, swings) = stroke.swing;
                let aside = width * (1.0 - 0.45 * t) * (t * swings * std::f32::consts::TAU).sin();
                let (x, y) = (stroke.from.0 + dx * t - dy / length * aside, stroke.from.1 + dy * t + dx / length * aside);
                return Some(Pour { x, y, height: stroke.lifted as u8 as f32, flow: stroke.flow });
            }
            start += stroke.seconds;
            if time < start + PAUSE {
                return Some(Pour { x: stroke.to.0, y: stroke.to.1, height: 0.5, flow: 0.0 });
            }
            start += PAUSE;
        }
        None
    }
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
    /// Nothing that anybody would recognise is no pattern.
    pub pattern: Option<Pattern>,
    pub star: Star,
    pub likeness: f32,
}

/// The top of a cup while milk is poured into it.
pub struct Surface {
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
    foam: f32,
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

impl Surface {
    /// `fill` is how full the cup is already, `foam` how much of the milk is foam.
    pub fn new(fill: f32, foam: f32) -> Self {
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
            fill,
            foam,
        }
    }
}

impl Surface {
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
        // Far below the rim every stream comes from high up.
        let height = pour.height.max(((DRAWING_FROM + 0.04 - self.fill) / 0.04).clamp(0.0, 1.0));
        let rate = if self.fill < DRAWING_FROM { FILL_MIXING } else { FILL_DRAWING };
        self.fill = (self.fill + flow * dt * rate).min(1.0);
        self.apply_spout(dt, Pour { flow, height, ..pour });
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
        let grip = (DRAG * dt).min(1.0) * pour.flow * (1.0 - (1.0 - PLUNGE_GRIP) * high.min(1.0));
        let laid = 1.0 - (-30.0 * low * dt).exp();
        let white = 0.45 + 0.55 * (self.foam / DRAWING_FOAM.0).min(1.0);
        let cut = 1.0 - (-PLUNGE_CUT * high * dt).exp();
        let radius = SPOUT_RADIUS * (1.0 + high * (PLUNGE_WIDTH - 1.0) + low * 1.6 * (self.foam - DRAWING_FOAM.1).max(0.0));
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
                    self.milk[i] += (white - self.milk[i]).max(0.0) * laid;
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

    /// The picture on a grid of `SKETCH` by `SKETCH`.
    pub fn sketch(&self) -> Vec<f32> {
        let step = N / SKETCH;
        (0..SKETCH * SKETCH)
            .map(|i| {
                let (x, y) = (i % SKETCH * step, i / SKETCH * step);
                (0..step * step).map(|k| self.milk[at(x + k % step, y + k / step)]).sum::<f32>() / (step * step) as f32
            })
            .collect()
    }

    /// The picture comes out as whatever it resembles most.
    pub fn score(&self) -> Score {
        let sketch = self.sketch();
        let Some(mine) = outline(&sketch) else { return Score { pattern: None, star: Star::None, likeness: 0.0 } };
        let (pattern, likeness) = Pattern::ALL
            .into_iter()
            .filter_map(|p| Some((p, alike(&mine, &outline(&p.sketch())?))))
            .max_by(|a, b| claim(a).total_cmp(&claim(b)))
            .unwrap_or((Pattern::Moon, 0.0));
        let star = match likeness {
            l if l > 0.79 => Star::Diamond,
            l if l > 0.67 => Star::Gold,
            l if l > 0.54 => Star::Silver,
            l if l > 0.42 => Star::Bronze,
            _ => Star::None,
        };
        Score { pattern: (star > Star::None).then_some(pattern), star: star.min(pattern.most()), likeness }
    }
}

pub const SKETCH: usize = 64;

/// Pictures of every pattern while a calm hand pours it. Written by `cargo run --release --example sketches`.
static SKETCHES: &[u8; SKETCH * SKETCH * FRAMES * Pattern::ALL.len()] = include_bytes!("sketches.bin");
pub const FRAMES: usize = 20;

impl Pattern {
    /// The picture after a part of the pour. The last frame is the finished one.
    pub fn frame(self, frame: usize) -> &'static [u8] {
        &SKETCHES[(self as usize * FRAMES + frame) * SKETCH * SKETCH..][..SKETCH * SKETCH]
    }

    fn sketch(self) -> Vec<f32> {
        self.frame(FRAMES - 1).iter().map(|v| *v as f32 / 255.0).collect()
    }

    pub fn seconds(self) -> f32 {
        self.strokes().iter().map(|s| s.seconds + PAUSE).sum()
    }

    /// Pours it into a cup that is ready to be drawn on.
    pub fn film(self) -> Vec<Vec<f32>> {
        const TICK: f32 = 1.0 / 60.0;
        let mut surface = Surface::new(DRAWING_FROM + 0.04, 0.3);
        let (mut time, mut film) = (0.0, Vec::new());
        while let Some(pour) = self.hand(time) {
            surface.step(TICK, pour);
            time += TICK;
            if film.len() + 1 < FRAMES && time / self.seconds() > film.len() as f32 / (FRAMES - 1) as f32 {
                film.push(surface.sketch());
            }
        }
        film.push(surface.sketch());
        film
    }
}

const OUTLINE: usize = 28;

/// The picture moved to the middle, brought to one size and slightly blurred, so that only its shape counts.
/// Without its wider surroundings, because every blob is bright in the middle.
fn outline(sketch: &[f32]) -> Option<Vec<f32>> {
    let spot = |i: usize| ((i % SKETCH) as f32, (i / SKETCH) as f32);
    let weigh = |f: &dyn Fn(f32, f32) -> f32| sketch.iter().enumerate().map(|(i, m)| m * f(spot(i).0, spot(i).1)).sum::<f32>();
    let mass = weigh(&|_, _| 1.0);
    if mass < 0.03 * (SKETCH * SKETCH) as f32 {
        return None;
    }
    let (cx, cy) = (weigh(&|x, _| x) / mass, weigh(&|_, y| y) / mass);
    let size = (weigh(&|x, y| (x - cx).powi(2) + (y - cy).powi(2)) / mass).sqrt();
    let step = 4.4 * size / OUTLINE as f32;
    let value = |x: f32, y: f32| {
        let (x, y) = (x.round(), y.round());
        let inside = (0.0..SKETCH as f32).contains(&x) && (0.0..SKETCH as f32).contains(&y);
        if inside { sketch[y as usize * SKETCH + x as usize] } else { 0.0 }
    };
    let place = |i: usize| (i as f32 + 0.5 - OUTLINE as f32 / 2.0) * step;
    let blurred = |i: usize| {
        let (x, y) = (cx + place(i % OUTLINE), cy + place(i / OUTLINE));
        (0..25).map(|k| value(x + ((k % 5) as f32 - 2.0) * 0.6 * step, y + ((k / 5) as f32 - 2.0) * 0.6 * step)).sum::<f32>() / 25.0
    };
    let near: Vec<f32> = (0..OUTLINE * OUTLINE).map(blurred).collect();
    let around = |i: usize| {
        let (x, y) = ((i % OUTLINE) as i32, (i / OUTLINE) as i32);
        let pick = |k: i32| {
            let (x, y) = (x + k % 9 - 4, y + k / 9 - 4);
            let inside = (0..OUTLINE as i32).contains(&x) && (0..OUTLINE as i32).contains(&y);
            if inside { near[y as usize * OUTLINE + x as usize] } else { 0.0 }
        };
        (0..81).map(pick).sum::<f32>() / 81.0
    };
    Some((0..near.len()).map(|i| near[i] - around(i)).collect())
}

/// Every blob looks a bit like a moon, so unless it is a clean one, anything else comes first.
fn claim((pattern, likeness): &(Pattern, f32)) -> f32 {
    likeness - if *pattern == Pattern::Moon && *likeness < 0.95 { 0.1 } else { 0.0 }
}

/// Correlation of two outlines: 1 for the same shape.
fn alike(a: &[f32], b: &[f32]) -> f32 {
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
    let (ma, mb) = (mean(a), mean(b));
    let sum = |f: &dyn Fn(f32, f32) -> f32| a.iter().zip(b).map(|(a, b)| f(a - ma, b - mb)).sum::<f32>();
    sum(&|a, b| a * b) / (sum(&|a, _| a * a) * sum(&|_, b| b * b)).sqrt().max(1e-6)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pour(pattern: Pattern, foam: f32, hand: impl Fn(f32, Pour) -> Pour) -> Surface {
        let mut surface = Surface::new(DRAWING_FROM + 0.04, foam);
        let mut time = 0.0;
        while let Some(pour) = pattern.hand(time) {
            surface.step(1.0 / 60.0, hand(time, pour));
            time += 1.0 / 60.0;
        }
        surface
    }

    fn everywhere(check: impl Fn(Pattern) + Sync) {
        std::thread::scope(|scope| {
            for pattern in Pattern::ALL {
                let check = &check;
                scope.spawn(move || check(pattern));
            }
        });
    }

    #[test]
    fn a_slightly_shaky_hand_still_draws_every_pattern() {
        everywhere(|pattern| {
            let shaky = |t: f32, h: Pour| Pour { x: h.x * 0.92 + 0.06 * (t * 2.1).sin(), y: h.y * 0.92 + 0.06 * (t * 1.7 + 2.0).cos(), ..h };
            let score = pour(pattern, 0.3, shaky).score();
            assert_eq!(score.pattern, Some(pattern));
            assert!(score.star >= pattern.most().min(Star::Gold), "{} {:?} {}", pattern.name(), score.star, score.likeness);
        });
    }

    #[test]
    fn the_kept_sketches_are_up_to_date() {
        everywhere(|pattern| {
            let off = pattern.film()[FRAMES - 1].iter().zip(pattern.sketch()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(off < 0.05, "{}: run the sketches example again", pattern.name());
        });
    }

    #[test]
    fn a_cup_that_is_hardly_filled_shows_nothing() {
        let mut surface = Surface::new(0.1, 0.3);
        for _ in 0..90 {
            surface.step(1.0 / 60.0, Pour { x: 0.0, y: 0.0, height: 0.0, flow: 1.0 });
        }
        assert_eq!(surface.score().star, Star::None);
    }

    #[test]
    fn foam_that_is_too_thick_or_missing_costs_the_fine_lines() {
        let likeness = |foam| pour(Pattern::Leaf, foam, |_, h| h).score().likeness;
        let good = likeness(0.3);
        assert!(good > likeness(0.8) + 0.05 && good > likeness(0.02) + 0.05);
    }
}
