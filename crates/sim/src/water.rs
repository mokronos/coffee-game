//! Water made of a thousand drops that push each other apart. Lengths are pixels, y points down.

pub const STEP: f32 = 1.0 / 120.0;
pub const GRAVITY: f32 = 420.0;
/// How far a drop feels its neighbours.
const REACH: f32 = 7.6;
/// How far apart drops lie at rest.
pub const SPACING: f32 = 3.5;
/// What a drop at rest feels.
const REST: f32 = 2.0;
const PUSH: f32 = 0.065;
const NEAR_PUSH: f32 = 0.1;
const PULL: f32 = 0.35;
const SMOOTH: f32 = 0.05;
const TOP_SPEED: f32 = 420.0;
const SKIN: f32 = 1.2;

#[derive(Clone, Copy)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Area {
    pub const fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self { left, top, right, bottom }
    }

    pub fn holds(&self, [x, y]: [f32; 2]) -> bool {
        x > self.left && x < self.right && y > self.top && y < self.bottom
    }

    /// The shortest way out for something round.
    pub fn eject(&self, at: &mut [f32; 2], radius: f32) -> bool {
        let wide = Area::new(self.left - radius, self.top - radius, self.right + radius, self.bottom + radius);
        if !wide.holds(*at) {
            return false;
        }
        let ways = [at[0] - wide.left, wide.right - at[0], at[1] - wide.top, wide.bottom - at[1]];
        let least = ways.iter().copied().fold(f32::MAX, f32::min);
        match ways.iter().position(|w| *w == least) {
            Some(0) => at[0] = wide.left,
            Some(1) => at[0] = wide.right,
            Some(2) => at[1] = wide.top,
            _ => at[1] = wide.bottom,
        }
        true
    }
}

#[derive(Clone, Copy)]
pub struct Drop {
    pub at: [f32; 2],
    pub before: [f32; 2],
    pub speed: [f32; 2],
    /// White water, from 0 to 1.
    pub foam: f32,
    pub crowd: f32,
    near: f32,
}

impl Drop {
    pub fn new(at: [f32; 2], speed: [f32; 2]) -> Self {
        Self { at, before: at, speed, foam: 0.0, crowd: 0.0, near: 0.0 }
    }
}

pub struct Water {
    pub drops: Vec<Drop>,
    room: Area,
    columns: usize,
    rows: usize,
    /// Where the drops of each cell begin in `order`.
    starts: Vec<u32>,
    order: Vec<u32>,
    pairs: Vec<(u32, u32, f32, [f32; 2])>,
}

impl Water {
    pub fn new(room: Area) -> Self {
        let columns = ((room.right - room.left) / REACH) as usize + 1;
        let rows = ((room.bottom - room.top) / REACH) as usize + 1;
        Self { drops: Vec::new(), room, columns, rows, starts: vec![0; columns * rows + 1], order: Vec::new(), pairs: Vec::new() }
    }

    fn cell(&self, at: [f32; 2]) -> (usize, usize) {
        let part = |v: f32, count: usize| ((v / REACH).max(0.0) as usize).min(count - 1);
        (part(at[0] - self.room.left, self.columns), part(at[1] - self.room.top, self.rows))
    }

    fn sort(&mut self) {
        self.starts.fill(0);
        let cells: Vec<usize> = self.drops.iter().map(|d| self.cell(d.at)).map(|(x, y)| y * self.columns + x).collect();
        for &cell in &cells {
            self.starts[cell + 1] += 1;
        }
        for i in 1..self.starts.len() {
            self.starts[i] += self.starts[i - 1];
        }
        self.order.resize(self.drops.len(), 0);
        let mut next = self.starts.clone();
        for (i, &cell) in cells.iter().enumerate() {
            self.order[next[cell] as usize] = i as u32;
            next[cell] += 1;
        }
    }

    fn near(&self, at: [f32; 2]) -> impl Iterator<Item = usize> + '_ {
        let (column, row) = self.cell(at);
        let columns = column.saturating_sub(1)..(column + 2).min(self.columns);
        (row.saturating_sub(1)..(row + 2).min(self.rows)).flat_map(move |y| {
            let (from, to) = (self.starts[y * self.columns + columns.start], self.starts[y * self.columns + columns.end]);
            self.order[from as usize..to as usize].iter().map(|&i| i as usize)
        })
    }

    /// How deep something is in the water, from 0 to 1, and how the water moves there.
    pub fn feel(&self, at: [f32; 2]) -> (f32, [f32; 2]) {
        let (mut whole, mut speed) = (0.0, [0.0; 2]);
        for drop in self.near(at).map(|i| &self.drops[i]) {
            let q = (drop.at[0] - at[0]).hypot(drop.at[1] - at[1]) / REACH;
            if q < 1.0 {
                let weight = (1.0 - q) * (1.0 - q);
                whole += weight;
                speed = [speed[0] + weight * drop.speed[0], speed[1] + weight * drop.speed[1]];
            }
        }
        if whole < 0.01 { (0.0, [0.0; 2]) } else { ((whole / REST).min(1.0), speed.map(|v| v / whole)) }
    }

    /// One `STEP`. `solids` keeps a drop out of everything that is not water.
    pub fn step(&mut self, mut solids: impl FnMut(&mut Drop)) {
        for drop in &mut self.drops {
            drop.speed[1] += GRAVITY * STEP;
            let fast = drop.speed[0].hypot(drop.speed[1]);
            if fast > TOP_SPEED {
                drop.speed = drop.speed.map(|v| v * TOP_SPEED / fast);
            }
            drop.before = drop.at;
            drop.at = [drop.at[0] + drop.speed[0] * STEP, drop.at[1] + drop.speed[1] * STEP];
            (drop.crowd, drop.near) = (0.0, 0.0);
        }
        self.sort();
        let mut pairs = std::mem::take(&mut self.pairs);
        pairs.clear();
        for i in 0..self.drops.len() {
            let at = self.drops[i].at;
            for j in self.near(at).filter(|&j| j > i) {
                let away = [self.drops[j].at[0] - at[0], self.drops[j].at[1] - at[1]];
                let square = away[0] * away[0] + away[1] * away[1];
                if square < REACH * REACH {
                    let far = square.sqrt().max(0.01);
                    pairs.push((i as u32, j as u32, 1.0 - far / REACH, away.map(|v| v / far)));
                }
            }
        }
        for &(i, j, close, _) in &pairs {
            for k in [i, j] {
                let drop = &mut self.drops[k as usize];
                drop.crowd += close * close;
                drop.near += close * close * close;
            }
        }
        for &(i, j, close, way) in &pairs {
            let (a, b) = (self.drops[i as usize], self.drops[j as usize]);
            let press = |d: &Drop| (d.crowd - REST).max(-PULL);
            let push = PUSH * (press(&a) + press(&b)) * close + NEAR_PUSH * (a.near + b.near) * close * close;
            let push = (push * 0.5).clamp(-0.4, 1.2);
            let drag = [0, 1].map(|k| (b.speed[k] - a.speed[k]) * close * SMOOTH * STEP);
            for (k, side) in [(i, -1.0), (j, 1.0)] {
                let drop = &mut self.drops[k as usize];
                drop.at[0] += side * (way[0] * push - drag[0]);
                drop.at[1] += side * (way[1] * push - drag[1]);
            }
        }
        self.pairs = pairs;
        for drop in &mut self.drops {
            solids(drop);
            let speed = [(drop.at[0] - drop.before[0]) / STEP, (drop.at[1] - drop.before[1]) / STEP];
            let hit = (speed[0] - drop.speed[0]).hypot(speed[1] - drop.speed[1]);
            drop.foam = (drop.foam + ((hit - 45.0) * 0.004).max(0.0) - 1.6 * STEP).clamp(0.0, 1.0);
            drop.speed = speed;
        }
    }

    pub fn keep(&mut self, area: &Area) {
        self.drops.retain(|drop| area.holds(drop.at));
        self.sort();
    }

    pub fn eject(drop: &mut Drop, solid: &Area) -> bool {
        solid.eject(&mut drop.at, SKIN)
    }
}

/// A picture of moving things that is painted anew every frame, four bytes per pixel.
pub struct Picture<'a> {
    pub pixels: &'a mut [u8],
    pub width: usize,
    /// Place of its upper left corner.
    pub corner: [f32; 2],
}

const BLOB: f32 = 4.7;
const SKIES: [[u8; 3]; 2] = [[0xee, 0xfb, 0xf4], [0x93, 0xd3, 0xd6]];
const DEEP: [[u8; 3]; 5] = [[0x5c, 0xb0, 0xc4], [0x49, 0x9d, 0xb8], [0x3a, 0x8b, 0xab], [0x31, 0x7a, 0x9d], [0x2a, 0x6a, 0x8f]];

impl Picture<'_> {
    pub fn dot(&mut self, x: i32, y: i32, color: [u8; 3], share: f32) {
        let height = self.pixels.len() / 4 / self.width;
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= height {
            return;
        }
        let i = (y as usize * self.width + x as usize) * 4;
        let pixel = &mut self.pixels[i..i + 4];
        let share = if pixel[3] == 0 { 1.0 } else { share };
        for k in 0..3 {
            pixel[k] = (pixel[k] as f32 + (color[k] as f32 - pixel[k] as f32) * share) as u8;
        }
        pixel[3] = 0xff;
    }

    pub fn line(&mut self, from: [f32; 2], to: [f32; 2], radius: f32, color: impl Fn(f32) -> [u8; 3]) {
        let along = [to[0] - from[0], to[1] - from[1]];
        let length = along[0].hypot(along[1]).max(0.01);
        let low = [0, 1].map(|k| (from[k].min(to[k]) - self.corner[k] - radius - 1.0) as i32);
        let high = [0, 1].map(|k| (from[k].max(to[k]) - self.corner[k] + radius + 1.0) as i32);
        for y in low[1]..=high[1] {
            for x in low[0]..=high[0] {
                let off = [x as f32 + self.corner[0] - from[0], y as f32 + self.corner[1] - from[1]];
                let share = ((off[0] * along[0] + off[1] * along[1]) / length / length).clamp(0.0, 1.0);
                let far = (off[0] - share * along[0]).hypot(off[1] - share * along[1]);
                if far <= radius {
                    self.dot(x, y, color(far / radius), 1.0);
                }
            }
        }
    }

    /// Paints a small shape around a place; `color` gets offsets from the middle.
    pub fn stamp(&mut self, at: [f32; 2], radius: i32, share: f32, color: impl Fn(f32, f32) -> Option<[u8; 3]>) {
        let place = [at[0] - self.corner[0], at[1] - self.corner[1]];
        let middle = place.map(|v| v.floor() as i32);
        for y in -radius..=radius {
            for x in -radius..=radius {
                if let Some(color) = color(x as f32, y as f32) {
                    self.dot(middle[0] + x, middle[1] + y, color, share);
                }
            }
        }
    }
}

impl Water {
    pub fn paint(&self, picture: &mut Picture) {
        let (width, height) = (picture.width, picture.pixels.len() / 4 / picture.width);
        let mut field = vec![[0.0f32; 2]; width * height];
        // The first and last pixel of every row that water reaches.
        let mut reach = vec![(width, 0); height];
        for drop in &self.drops {
            let [x, y] = [drop.at[0] - picture.corner[0], drop.at[1] - picture.corner[1]];
            let span = |v: f32, most: usize| (v - BLOB).max(0.0) as usize..((v + BLOB + 1.0).max(0.0) as usize).min(most);
            for j in span(y, height) {
                reach[j] = (reach[j].0.min(span(x, width).start), reach[j].1.max(span(x, width).end));
                for i in span(x, width) {
                    let q = ((i as f32 + 0.5 - x).powi(2) + (j as f32 + 0.5 - y).powi(2)) / (BLOB * BLOB);
                    if q < 1.0 {
                        let weight = (1.0 - q) * (1.0 - q);
                        let spot = &mut field[j * width + i];
                        spot[0] += weight;
                        spot[1] += weight * drop.foam;
                    }
                }
            }
        }
        picture.pixels.fill(0);
        let mut depth = vec![0u16; width];
        for (y, &(from, to)) in reach.iter().enumerate() {
            let to = to.max(from);
            depth[..from].fill(0);
            depth[to..].fill(0);
            for x in from..to {
                let spot = field[y * width + x];
                if spot[0] < 0.62 {
                    depth[x] = 0;
                    continue;
                }
                let pixel = &mut picture.pixels[(y * width + x) * 4..][..4];
                depth[x] += 1;
                let white = spot[1] / spot[0];
                let speckle = grain(x, y);
                let color = match depth[x] {
                    _ if white > 0.42 + 0.4 * speckle => SKIES[0],
                    1 => SKIES[0],
                    2 => SKIES[1],
                    _ if white > 0.2 + 0.4 * speckle => SKIES[1],
                    d => DEEP[((d as usize - 3) / 4).min(4)],
                };
                pixel[..3].copy_from_slice(&color);
                pixel[3] = if depth[x] < 3 || white > 0.4 { 0xff } else { 0xd8 };
            }
        }
        for drop in self.drops.iter().step_by(5) {
            let fast = drop.speed[0].hypot(drop.speed[1]);
            let long = (fast * 0.045).min(6.0) as i32;
            let [x, y] = [drop.at[0] - picture.corner[0], drop.at[1] - picture.corner[1]];
            for k in 0..long {
                let back = k as f32 / fast.max(1.0);
                let (x, y) = ((x - drop.speed[0] * back) as i32, (y - drop.speed[1] * back) as i32);
                let inside = x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height && field[y as usize * width + x as usize][0] >= 0.62;
                if inside {
                    picture.dot(x, y, SKIES[1], 0.55);
                }
            }
        }
    }
}

/// The same scattered number between 0 and 1 for the same place.
fn grain(x: usize, y: usize) -> f32 {
    let mixed = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    (mixed ^ (mixed >> 16)) as f32 / u32::MAX as f32
}
