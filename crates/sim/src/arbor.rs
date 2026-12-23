//! Paints the skill trees: limbs, leaves and the light in the wood that has grown.
//! It lives here because this crate is always optimised.

use std::{collections::BTreeSet, f32::consts::PI};

use crate::{
    figures::{Shape, form, parts},
    rng::Rng,
    skills::{Skill, Tree, Which},
};

type Point = (f32, f32);
pub(crate) type Rgb = [u8; 3];

const DUSK_WOOD: [Rgb; 5] = [[0x1b, 0x1e, 0x35], [0x2b, 0x2f, 0x4d], [0x40, 0x44, 0x67], [0x5a, 0x5d, 0x82], [0x7b, 0x7e, 0xa3]];
const WARM_WOOD: [Rgb; 5] = [[0x4a, 0x24, 0x1c], [0x7e, 0x43, 0x2a], [0xb0, 0x68, 0x3c], [0xdb, 0x99, 0x56], [0xf9, 0xd1, 0x8c]];
const DUSK_LEAF: [Rgb; 4] = [[0x17, 0x2c, 0x3c], [0x1f, 0x40, 0x4c], [0x2b, 0x56, 0x5d], [0x3f, 0x73, 0x72]];
const WARM_LEAF: [Rgb; 4] = [[0x1f, 0x4a, 0x35], [0x3c, 0x7a, 0x3e], [0x6b, 0xa0, 0x46], [0xb4, 0xd4, 0x62]];
const EDGE: Rgb = [0x0c, 0x10, 0x20];
const GOLD: Rgb = [0xff, 0xc8, 0x6b];
const STARLIGHT: Rgb = [0x8f, 0xb4, 0xd8];

pub struct Painting {
    pub width: usize,
    pub height: usize,
    /// Where the point (0, 0) of what is painted lies in the picture.
    pub origin: Point,
    pub pixels: Vec<u8>,
}

impl Painting {
    pub(crate) fn put(&mut self, x: i32, y: i32, color: Rgb, alpha: f32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let i = (y as usize * self.width + x as usize) * 4;
        let below = self.pixels[i + 3] as f32 / 255.0;
        let whole = alpha + below * (1.0 - alpha);
        if whole <= 0.0 {
            return;
        }
        for c in 0..3 {
            let mixed = (color[c] as f32 * alpha + self.pixels[i + c] as f32 * below * (1.0 - alpha)) / whole;
            self.pixels[i + c] = mixed as u8;
        }
        self.pixels[i + 3] = (whole * 255.0) as u8;
    }
}

/// How far a tree reaches: left, top, right, bottom.
fn bounds(which: Which) -> (f32, f32, f32, f32) {
    match which {
        Which::Great => (-590.0, -590.0, 590.0, 590.0),
        Which::Of(_) => (-160.0, -215.0, 160.0, 78.0),
    }
}

/// The point where a twig bends, so that nothing is quite straight.
fn bend(tree: &Tree, (a, b): (usize, usize)) -> Point {
    let (p, q) = (tree.nodes[a].at, tree.nodes[b].at);
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let side = tree.curl * if (a * 7 + b * 13) % 5 < 2 { -1.0 } else { 1.0 } * (0.08 + 0.05 * ((a * 3 + b) % 4) as f32);
    ((p.0 + q.0) / 2.0 - dy * side, (p.1 + q.1) / 2.0 + dx * side)
}

fn on_curve(p: Point, c: Point, q: Point, t: f32) -> Point {
    let (u, v, w) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
    (u * p.0 + v * c.0 + w * q.0, u * p.1 + v * c.1 + w * q.1)
}

/// A point on the way from one node to its neighbour.
pub fn along(tree: &Tree, from: usize, to: usize, t: f32) -> Point {
    let twig = tree.twigs.iter().copied().find(|&(a, b)| (a, b) == (from, to) || (b, a) == (from, to)).unwrap_or((from, to));
    on_curve(tree.nodes[from].at, bend(tree, twig), tree.nodes[to].at, t)
}

struct Limb {
    from: Point,
    over: Point,
    to: Point,
    thick: (f32, f32),
    warm: (f32, f32),
    leaves: bool,
}

/// Steps from the nearest root to every node.
fn depths(tree: &Tree) -> Vec<usize> {
    let mut depth = vec![usize::MAX; tree.nodes.len()];
    let mut next: Vec<usize> = tree.roots.clone();
    next.iter().for_each(|&r| depth[r] = 0);
    while !next.is_empty() {
        let mut later = Vec::new();
        for i in next {
            for &(a, b) in &tree.twigs {
                for (x, y) in [(a, b), (b, a)] {
                    if x == i && depth[y] == usize::MAX {
                        depth[y] = depth[i] + 1;
                        later.push(y);
                    }
                }
            }
        }
        next = later;
    }
    depth
}

fn limbs(which: Which, taken: &BTreeSet<u16>) -> Vec<Limb> {
    let tree = which.tree();
    if which != Which::Great {
        let warm = |i: usize| taken.contains(&tree.nodes[i].id) as u8 as f32;
        let thread = |&(a, b): &(usize, usize)| Limb { from: tree.nodes[a].at, over: bend(tree, (a, b)), to: tree.nodes[b].at, thick: (1.7, 1.7), warm: (warm(a), warm(b)), leaves: false };
        return tree.twigs.iter().map(thread).collect();
    }
    let depth = depths(tree);
    let warm = |i: usize| taken.contains(&tree.nodes[i].id) as u8 as f32;
    let thick = |d: usize| (7.4 - 1.05 * d as f32).max(1.7);
    let mut limbs: Vec<Limb> = tree
        .twigs
        .iter()
        .map(|&(a, b)| Limb {
            from: tree.nodes[a].at,
            over: bend(tree, (a, b)),
            to: tree.nodes[b].at,
            thick: (thick(depth[a].max(1)), thick(depth[b].max(1))),
            warm: (warm(a), warm(b)),
            leaves: true,
        })
        .collect();
    for &root in &tree.roots {
        let at = tree.nodes[root].at;
        limbs.push(Limb { from: (0.0, 0.0), over: (at.0 * 0.5 - at.1 * 0.16, at.1 * 0.5 + at.0 * 0.16), to: at, thick: (15.0, 7.2), warm: (1.0, warm(root)), leaves: false });
    }
    limbs
}

/// The same scattered number between 0 and 1 for the same place.
pub(crate) fn grain(x: i32, y: i32) -> f32 {
    let mixed = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    (mixed ^ (mixed >> 16)) as f32 / u32::MAX as f32
}

fn dither(x: i32, y: i32) -> f32 {
    const GRID: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (GRID[(y & 3) as usize][(x & 3) as usize] as f32 + 0.5) / 16.0
}

fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t.clamp(0.0, 1.0)) as u8)
}

#[derive(Clone, Copy)]
struct Bark {
    /// Distance from the middle of the limb, 1 at its edge.
    off: f32,
    side: Point,
    along: f32,
    warm: f32,
}

/// The whole tree at a scale, with buds as dots when it is too small for pictures of them.
pub fn paint(which: Which, taken: &BTreeSet<u16>, scale: f32) -> Painting {
    let tree = which.tree();
    let (left, top, right, bottom) = bounds(which);
    let (width, height) = (((right - left) * scale).ceil() as usize, ((bottom - top) * scale).ceil() as usize);
    let mut picture = Painting { width, height, origin: (-left * scale, -top * scale), pixels: vec![0; width * height * 4] };
    let on = |(x, y): Point| ((x - left) * scale, (y - top) * scale);
    if which == Which::Great {
        star_map(&mut picture, scale);
    }
    if let Which::Of(skill) = which {
        if form(skill).grounded {
            mound(&mut picture, on((0.0, 60.0)));
        }
        figure(&mut picture, skill, taken, scale);
    }
    let limbs = limbs(which, taken);
    let nothing = Bark { off: 9.0, side: (0.0, 0.0), along: 0.0, warm: 0.0 };
    let mut bark = vec![nothing; width * height];
    let mut aura = vec![0f32; width * height];
    let (w, h) = (width as i32, height as i32);
    for limb in &limbs {
        let long = (limb.to.0 - limb.from.0).hypot(limb.to.1 - limb.from.1) * scale;
        let steps = (long * 1.6).ceil().max(2.0) as usize;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let (x, y) = on(on_curve(limb.from, limb.over, limb.to, t));
            let warm = limb.warm.0 + (limb.warm.1 - limb.warm.0) * ((t - 0.25) * 2.0).clamp(0.0, 1.0);
            let knot = 1.0 + 0.09 * (t * long * 0.23 + limb.from.0).sin();
            let thick = ((limb.thick.0 + (limb.thick.1 - limb.thick.0) * t) * (1.0 + 0.22 * warm) * knot * scale).max(if limb.leaves { 0.75 } else { 0.55 });
            let reach = thick + 11.0 * scale * warm;
            for py in ((y - reach) as i32).max(0)..=((y + reach) as i32 + 1).min(h - 1) {
                for px in ((x - reach) as i32).max(0)..=((x + reach) as i32 + 1).min(w - 1) {
                    let (dx, dy) = (px as f32 - x, py as f32 - y);
                    let far = dx.hypot(dy);
                    let i = (py * w + px) as usize;
                    let off = far / thick;
                    if off <= 1.0 && off < bark[i].off {
                        bark[i] = Bark { off, side: (dx / thick, dy / thick), along: t * long / scale, warm };
                    }
                    if far < reach && warm > 0.0 {
                        aura[i] = aura[i].max(warm * (1.0 - far / reach));
                    }
                }
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let here = bark[i];
            if here.off <= 1.0 {
                let up = (1.0 - here.off * here.off).max(0.0).sqrt();
                let light = 0.2 - 0.42 * here.side.0 - 0.5 * here.side.1 + 0.42 * up;
                let across = here.side.0 - here.side.1;
                let ridge = ((across * 5.0 + (here.along * 0.21).sin() * 1.4).sin() > 0.72) as u8 as f32;
                let tone = light - 0.17 * ridge + 0.14 * (grain(x / 2, y) - 0.5);
                // The threads of a figure are starlight, not wood.
                if which != Which::Great {
                    let t = (here.warm > dither(x, y)) as u8 as f32;
                    picture.put(x, y, blend(STARLIGHT, [0xff, 0xf3, 0xc0], t), 0.75 + 0.25 * t);
                    continue;
                }
                let step = ((tone * 5.0) as i32).clamp(0, 4) as usize;
                let t = if here.warm > 0.0 && here.warm < 1.0 { (here.warm > dither(x, y)) as u8 as f32 } else { here.warm };
                picture.put(x, y, blend(DUSK_WOOD[step], WARM_WOOD[step], t), 1.0);
                continue;
            }
            let touches = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                nx >= 0 && ny >= 0 && nx < w && ny < h && bark[(ny * w + nx) as usize].off <= 1.0
            });
            if touches && scale > 0.4 {
                picture.put(x, y, EDGE, 0.9);
            } else if aura[i] > 0.0 {
                let level = (aura[i] * 5.0 + dither(x, y)).floor() / 5.0;
                picture.put(x, y, GOLD, 0.34 * level * level);
            }
        }
    }
    leaves(&mut picture, tree, &limbs, scale, on);
    if which == Which::Great {
        heart(&mut picture, on((0.0, 0.0)), scale);
    }
    if scale < 0.8 {
        dots(&mut picture, tree, taken, scale, on);
    }
    picture
}

/// A closed line through the points without corners.
fn soften(points: &[Point], closed: bool) -> Vec<Point> {
    let n = points.len() as i32;
    let get = |i: i32| points[if closed { i.rem_euclid(n) } else { i.clamp(0, n - 1) } as usize];
    let ends = if closed { n } else { n - 1 };
    (0..ends)
        .flat_map(|i| {
            let (a, b, c, d) = (get(i - 1), get(i), get(i + 1), get(i + 2));
            (0..8).map(move |s| {
                let t = s as f32 / 8.0;
                let curve = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
                (curve(a.0, b.0, c.0, d.0), curve(a.1, b.1, c.1, d.1))
            })
        })
        .chain((!closed).then(|| get(n - 1)))
        .collect()
}

fn is_inside(outline: &[Point], (x, y): Point) -> bool {
    let mut inside = false;
    let mut last = outline[outline.len() - 1];
    for &p in outline {
        if (p.1 > y) != (last.1 > y) && x < (last.0 - p.0) * (y - p.1) / (last.1 - p.1) + p.0 {
            inside = !inside;
        }
        last = p;
    }
    inside
}

/// Which pixels a shape covers.
fn cover(shape: &Shape, width: usize, height: usize, at: impl Fn(usize, usize) -> Point) -> Vec<bool> {
    let outline = match shape {
        Shape::Blob(points) => soften(points, true),
        Shape::Stroke(points, ..) => soften(points, false),
        Shape::Poly(points) => points.clone(),
        Shape::Disc((x, y), rx, ry) => vec![(x - rx, y - ry), (x + rx, y + ry)],
        Shape::Ring((x, y), r, w) => vec![(x - r - w, y - r - w), (x + r + w, y + r + w)],
    };
    let room = if let Shape::Stroke(_, a, b) = shape { a.max(*b) } else { 0.0 };
    let (low, high) = outline.iter().fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(low, high), p| ((low.0.min(p.0), low.1.min(p.1)), (high.0.max(p.0), high.1.max(p.1))));
    let mut mask = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let p = at(x, y);
            if p.0 < low.0 - room || p.0 > high.0 + room || p.1 < low.1 - room || p.1 > high.1 + room {
                continue;
            }
            mask[y * width + x] = match shape {
                Shape::Blob(_) | Shape::Poly(_) => is_inside(&outline, p),
                Shape::Disc(c, rx, ry) => ((p.0 - c.0) / rx).hypot((p.1 - c.1) / ry) <= 1.0,
                Shape::Ring(c, r, w) => ((p.0 - c.0).hypot(p.1 - c.1) - r).abs() <= *w,
                Shape::Stroke(_, from, to) => outline.windows(2).enumerate().any(|(i, s)| {
                    let (dx, dy) = (s[1].0 - s[0].0, s[1].1 - s[0].1);
                    let t = (((p.0 - s[0].0) * dx + (p.1 - s[0].1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                    let wide = from + (to - from) * (i as f32 + t) / (outline.len() - 1) as f32;
                    (p.0 - s[0].0 - dx * t).hypot(p.1 - s[0].1 - dy * t) <= wide
                }),
            };
        }
    }
    mask
}

/// The picture of a craft: a shadow in the night sky that takes on its colours around everything that has grown.
fn figure(picture: &mut Painting, skill: Skill, taken: &BTreeSet<u16>, scale: f32) {
    const SHADE: [Rgb; 4] = [[0x18, 0x24, 0x40], [0x25, 0x35, 0x57], [0x34, 0x48, 0x6d], [0x4e, 0x67, 0x8c]];
    let (width, height, origin) = (picture.width, picture.height, picture.origin);
    let at = |x: usize, y: usize| ((x as f32 + 0.5 - origin.0) / scale, (y as f32 + 0.5 - origin.1) / scale);
    let nodes = &Which::Of(skill).tree().nodes;
    let grown: Vec<(Point, f32)> = nodes.iter().map(|n| (n.at, taken.contains(&n.id) as u8 as f32)).collect();
    let mut painted: Vec<Option<(usize, usize)>> = vec![None; width * height];
    let parts = parts(skill);
    for (n, part) in parts.iter().enumerate() {
        let mask = cover(&part.shape, width, height, at);
        let has = |x: i32, y: i32| x >= 0 && y >= 0 && x < width as i32 && y < height as i32 && mask[y as usize * width + x as usize];
        let bevel = (4.0 * scale).round().max(1.0) as i32;
        for y in 0..height as i32 {
            for x in 0..width as i32 {
                if !has(x, y) {
                    continue;
                }
                // Light comes from the top left.
                let tone = match () {
                    _ if !has(x + bevel, y + bevel) || !has(x, y + bevel / 2 + 1) => 0,
                    _ if !has(x - bevel / 2, y - bevel / 2) => 3,
                    _ if !has(x - 3 * bevel, y - 3 * bevel) || grain(x / 2, y / 2) > 0.97 => 2,
                    _ if !has(x + 3 * bevel, y + 3 * bevel) => (dither(x, y) > 0.5) as usize,
                    _ => 1 + (dither(x, y) > 0.72) as usize,
                };
                painted[y as usize * width + x as usize] = Some((n, tone));
            }
        }
    }
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            let get = |x: i32, y: i32| if x >= 0 && y >= 0 && x < width as i32 && y < height as i32 { painted[y as usize * width + x as usize] } else { None };
            let Some((n, tone)) = get(x, y) else {
                if scale > 0.4 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| get(x + dx, y + dy).is_some()) {
                    picture.put(x, y, EDGE, 0.9);
                }
                continue;
            };
            let p = at(x as usize, y as usize);
            let (lit, all) = grown.iter().fold((0.0, 1e-9), |(lit, all), &(q, warm)| {
                let near = (-((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)) / 700.0).exp();
                (lit + near * warm, all + near)
            });
            let color = if lit / all > 0.12 + 0.76 * dither(x, y) { parts[n].ramp[tone] } else { SHADE[tone] };
            // Overlapping parts are kept apart by a dark line.
            let seam = get(x + 1, y).is_some_and(|(m, _)| m > n) || get(x, y + 1).is_some_and(|(m, _)| m > n) || get(x - 1, y).is_some_and(|(m, _)| m > n) || get(x, y - 1).is_some_and(|(m, _)| m > n);
            picture.put(x, y, if seam && scale > 0.4 { blend(color, EDGE, 0.45) } else { color }, 1.0);
        }
    }
}

/// Faint circles with marks, as on an old map of the stars.
fn star_map(picture: &mut Painting, scale: f32) {
    let (mx, my) = picture.origin;
    for (r, dash) in [(156.0, 9.0), (330.0, 5.0), (520.0, 7.0), (527.0, 0.0)] {
        let around = (r * scale * PI * 2.0) as usize;
        for i in 0..around {
            let angle = i as f32 / around as f32 * PI * 2.0;
            let gap = dash > 0.0 && (i as f32 / scale) % (dash * 2.0) > dash;
            if !gap {
                picture.put((mx + angle.cos() * r * scale) as i32, (my + angle.sin() * r * scale) as i32, STARLIGHT, 0.2);
            }
        }
    }
    for i in 0..72 {
        let angle = i as f32 / 72.0 * PI * 2.0;
        let long = if i % 12 == 0 { 0.0 } else if i % 6 == 0 { 14.0 } else { 6.0 };
        for s in 0..(long * scale) as i32 {
            let r = (527.0 + s as f32 / scale) * scale;
            picture.put((mx + angle.cos() * r) as i32, (my + angle.sin() * r) as i32, STARLIGHT, 0.28);
        }
    }
}

fn leaves(picture: &mut Painting, tree: &Tree, limbs: &[Limb], scale: f32, on: impl Fn(Point) -> Point) {
    let mut rng = Rng::new(0x1eaf);
    for limb in limbs.iter().filter(|l| l.leaves) {
        let long = (limb.to.0 - limb.from.0).hypot(limb.to.1 - limb.from.1);
        let pairs = (long / 15.0) as usize;
        for p in 0..pairs {
            let t = (p as f32 + 0.5 + rng.range(-0.2, 0.2)) / pairs as f32;
            let at = on_curve(limb.from, limb.over, limb.to, t);
            let next = on_curve(limb.from, limb.over, limb.to, t + 0.02);
            let way = (next.1 - at.1).atan2(next.0 - at.0);
            let warm = limb.warm.0 + (limb.warm.1 - limb.warm.0) * t;
            if scale < 0.3 && warm < 0.6 {
                continue;
            }
            for side in [-1.0, 1.0] {
                let (turn, size, skip) = (rng.range(0.7, 1.15), rng.range(8.5, 14.5), rng.unit() < 0.22);
                let tip = (at.0 + (way + side * turn).cos() * size, at.1 + (way + side * turn).sin() * size);
                let crowded = tree.nodes.iter().any(|n| (n.at.0 - tip.0).hypot(n.at.1 - tip.1) < 11.0);
                if !skip && !crowded {
                    let size = size * (1.0 + 0.25 * warm);
                    leaf(picture, on(at), way + side * turn, size * scale, warm > 0.6);
                }
            }
        }
    }
}

/// A pointed, shiny coffee leaf.
fn leaf(picture: &mut Painting, (x, y): Point, angle: f32, long: f32, warm: bool) {
    let tones = if warm { WARM_LEAF } else { DUSK_LEAF };
    if long < 5.0 {
        for s in 0..=(long * 1.3) as i32 {
            let r = s as f32 / 1.3;
            picture.put((x + angle.cos() * r) as i32, (y + angle.sin() * r) as i32, tones[1 + (s as f32 > long * 0.5) as usize], 1.0);
        }
        return;
    }
    let half = long * 0.27;
    let reach = long as i32 + 2;
    for py in -reach..=reach {
        for px in -reach..=reach {
            let (fx, fy) = (px as f32, py as f32);
            let u = (fx * angle.cos() + fy * angle.sin()) / long;
            let v = -fx * angle.sin() + fy * angle.cos();
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let edge = half * (PI * u.powf(0.85)).sin().max(0.0) + 0.3;
            if v.abs() > edge {
                continue;
            }
            // The half that faces the light is brighter.
            let lit = v * angle.cos() - 0.2 * angle.sin() < 0.0;
            let tone = match () {
                _ if v.abs() < 0.45 => 3,
                _ if v.abs() > edge - 0.9 => 0,
                _ if lit => 2,
                _ => 1,
            };
            picture.put((x + fx) as i32, (y + fy) as i32, tones[tone], 1.0);
        }
    }
}

/// The small hill that something grows on.
fn mound(picture: &mut Painting, (cx, cy): Point) {
    const GRASS: [Rgb; 3] = [[0x24, 0x4c, 0x42], [0x38, 0x6a, 0x4a], [0x68, 0x95, 0x54]];
    const SOIL: [Rgb; 2] = [[0x2c, 0x23, 0x33], [0x45, 0x31, 0x3a]];
    for x in 0..picture.width as i32 {
        let side = (x as f32 - cx) / 118.0;
        if side.abs() >= 1.0 {
            continue;
        }
        let top = cy - 13.0 * (1.0 - side * side) + 2.0 * (side * 19.0).sin() * (1.0 - side * side);
        let bottom = cy + 14.0 * (1.0 - side * side).sqrt() - 5.0 * grain(x / 3, 7);
        let blade = if grain(x, 3) > 0.55 { 3.0 * grain(x, 4) } else { 0.0 };
        for y in (top - blade) as i32..bottom as i32 {
            let deep = y as f32 - top;
            let color = match () {
                _ if deep < 1.0 => GRASS[2],
                _ if deep < 4.0 + 3.0 * grain(x / 2, 9) => GRASS[1 - (grain(x, y) > 0.7) as usize],
                _ => SOIL[(grain(x / 3, y / 2) > 0.72) as usize],
            };
            picture.put(x, y, color, 1.0);
        }
    }
}

/// Where all limbs meet: a coffee bean that glows.
fn heart(picture: &mut Painting, (x, y): Point, scale: f32) {
    let (rx, ry) = (15.0 * scale, 11.0 * scale);
    let reach = (17.0 * scale) as i32 + 1;
    for py in -reach..=reach {
        for px in -reach..=reach {
            let (fx, fy) = (px as f32, py as f32);
            // The bean lies tilted.
            let (u, v) = ((fx * 0.86 + fy * 0.5) / rx, (fy * 0.86 - fx * 0.5) / ry);
            let far = u.hypot(v);
            if far > 1.12 {
                continue;
            }
            let groove = (v - 0.22 * (u * 3.0).sin()).abs() < 0.16;
            let color = match () {
                _ if far > 1.0 => EDGE,
                _ if groove => [0xff, 0xf0, 0xb4],
                _ if u + v < -0.75 => WARM_WOOD[4],
                _ if u + v < 0.1 => WARM_WOOD[3],
                _ if u + v < 0.8 => WARM_WOOD[2],
                _ => WARM_WOOD[1],
            };
            picture.put((x + fx) as i32, (y + fy) as i32, color, 1.0);
        }
    }
}

fn dots(picture: &mut Painting, tree: &Tree, taken: &BTreeSet<u16>, scale: f32, on: impl Fn(Point) -> Point) {
    use crate::skills::Size;
    for (i, node) in tree.nodes.iter().enumerate() {
        let has = taken.contains(&node.id);
        let (r, color): (f32, Rgb) = match (node.size, has) {
            (Size::Bud, true) => (6.5, [0xe2, 0x4b, 0x43]),
            (Size::Bud, false) if tree.can_take(i, taken) => (5.6, [0xa5, 0xc9, 0x5a]),
            (Size::Bud, false) => (5.0, [0x5d, 0x7c, 0x86]),
            (Size::Blossom, true) => (11.0, [0xff, 0xfa, 0xea]),
            (Size::Blossom, false) => (10.0, [0x9a, 0x9f, 0xc0]),
            (Size::Lantern, true) => (12.0, [0xff, 0xd3, 0x4d]),
            (Size::Lantern, false) => (11.0, [0x8a, 0x6f, 0x8f]),
        };
        let (x, y) = on(node.at);
        let r = (r * scale).max(1.0);
        if node.size == Size::Blossom && r > 3.0 {
            flower(picture, (x, y), r + 1.0, color, has);
            continue;
        }
        let reach = r as i32 + 2;
        for py in -reach..=reach {
            for px in -reach..=reach {
                let far = (px as f32).hypot(py as f32);
                if far <= r + 0.3 {
                    let shine = scale > 0.4 && px < 0 && py < 0 && far > r * 0.4 && far < r * 0.8;
                    picture.put(x as i32 + px, y as i32 + py, if shine { blend(color, [255; 3], 0.6) } else { color }, 1.0);
                } else if far <= r + 1.3 {
                    picture.put(x as i32 + px, y as i32 + py, EDGE, 0.85);
                }
            }
        }
    }
}

fn flower(picture: &mut Painting, (x, y): Point, r: f32, color: Rgb, open: bool) {
    let reach = r as i32 + 2;
    let petals = |px: f32, py: f32| r * (0.62 + 0.38 * (3.0 * py.atan2(px) + PI / 2.0).sin().abs());
    for (grow, color) in [(1.1, EDGE), (0.0, color)] {
        for py in -reach..=reach {
            for px in -reach..=reach {
                let (fx, fy) = (px as f32, py as f32);
                if fx.hypot(fy) <= petals(fx, fy) + grow {
                    let heart = grow == 0.0 && fx.hypot(fy) < r * 0.28;
                    picture.put(x as i32 + px, y as i32 + py, if heart && open { [0xef, 0xb8, 0x45] } else if heart { EDGE } else { color }, 1.0);
                }
            }
        }
    }
}

/// The sky behind the trees: dusk at the horizon, a band of stars above.
pub fn night(width: usize, height: usize) -> Vec<u8> {
    const TONES: [Rgb; 6] = [[0x0b, 0x12, 0x26], [0x0f, 0x1a, 0x33], [0x14, 0x24, 0x40], [0x1a, 0x30, 0x4d], [0x22, 0x3f, 0x5a], [0x2d, 0x50, 0x66]];
    let mut rng = Rng::new(0x57a2);
    let clouds: Vec<(f32, f32, f32)> = (0..26)
        .map(|i| {
            let k = i as f32 / 25.0;
            (k * width as f32 + rng.range(-20.0, 20.0), height as f32 * (0.86 - 0.66 * k) + rng.range(-26.0, 26.0), rng.range(26.0, 60.0))
        })
        .collect();
    let mut pixels = vec![0; width * height * 4];
    let mut put = |x: usize, y: usize, color: Rgb| pixels[(y * width + x) * 4..][..4].copy_from_slice(&[color[0], color[1], color[2], 255]);
    for y in 0..height {
        for x in 0..width {
            let haze: f32 = clouds.iter().map(|&(cx, cy, r)| (-((x as f32 - cx).powi(2) + ((y as f32 - cy) * 1.5).powi(2)) / (r * r)).exp()).sum();
            let tone = 0.5 + 1.5 * (y as f32 / height as f32).powi(2) + haze * 0.95;
            let step = (tone + dither(x as i32, y as i32) - 0.5).clamp(0.0, 5.0) as usize;
            put(x, y, TONES[step]);
        }
    }
    for _ in 0..width * height / 260 {
        let (x, y) = (1 + rng.index(width - 2), 1 + rng.index(height - 2));
        let bright = rng.unit();
        put(x, y, blend([0x4d, 0x6c, 0x8e], [0xe8, 0xf4, 0xff], bright * bright));
        if bright > 0.97 {
            for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                put(nx, ny, [0x5b, 0x7f, 0xa3]);
            }
        }
    }
    pixels
}
