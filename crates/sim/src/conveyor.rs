//! Paints a belt between two machines in every direction it was laid.

use crate::arbor::{Painting, Rgb, grain};

type Point = (f32, f32);

/// From the middle of the belt to its edge.
const HALF: f32 = 7.4;
const RAIL: f32 = 4.7;
/// How high it stands above the ground.
const LEGS: i32 = 3;
const ROLLER: f32 = 7.0;
pub const FRAMES: usize = 4;

const OUTLINE: Rgb = [0x3f, 0x22, 0x29];
const WOOD: [Rgb; 3] = [[0x96, 0x57, 0x3a], [0xc4, 0x80, 0x4a], [0xe3, 0xab, 0x68]];
const SIDE: [Rgb; 2] = [[0x6b, 0x3a, 0x2e], [0x4e, 0x2a, 0x2a]];
const COPPER: [Rgb; 4] = [[0x94, 0x45, 0x2a], [0xcc, 0x6b, 0x2f], [0xea, 0x9a, 0x3e], [0xfd, 0xe7, 0x9a]];
const GAP: Rgb = [0x2b, 0x1a, 0x24];

#[derive(Clone, Copy)]
struct Near {
    far: f32,
    along: f32,
    /// Towards the light from the upper left when it is positive.
    lit: f32,
}

/// One of `FRAMES` pictures of the turning rollers.
pub fn paint(path: &[Point], frame: usize) -> Painting {
    let edge = |pick: fn(f32, f32) -> f32, of: fn(&Point) -> f32| path.iter().map(of).reduce(pick).unwrap_or(0.0);
    let (left, top) = ((edge(f32::min, |p| p.0) - 10.0).floor(), (edge(f32::min, |p| p.1) - 10.0).floor());
    let width = (edge(f32::max, |p| p.0) - left + 10.0).ceil() as usize;
    let height = (edge(f32::max, |p| p.1) - top + 16.0).ceil() as usize;
    let mut near = vec![Near { far: 99.0, along: 0.0, lit: 0.0 }; width * height];
    let mut gone = 0.0;
    for pair in path.windows(2) {
        let (a, b) = ((pair[0].0 - left, pair[0].1 - top), (pair[1].0 - left, pair[1].1 - top));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy).max(0.01);
        let span = |p: f32, q: f32, most: usize| ((p.min(q) - HALF - 1.0).max(0.0) as usize)..((p.max(q) + HALF + 2.0) as usize).min(most);
        for y in span(a.1, b.1, height) {
            for x in span(a.0, b.0, width) {
                let (px, py) = (x as f32 - a.0, y as f32 - a.1);
                let along = ((px * dx + py * dy) / long).clamp(0.0, long);
                let (ox, oy) = (px - dx / long * along, py - dy / long * along);
                let far = ox.hypot(oy);
                let i = y * width + x;
                if far < near[i].far {
                    near[i] = Near { far, along: gone + along, lit: -ox * 0.5 - oy };
                }
            }
        }
        gone += long;
    }
    let mut picture = Painting { width, height, origin: (-left, -top), pixels: vec![0; width * height * 4] };
    let at = |x: i32, y: i32| if y < 0 { None } else { Some(near[y as usize * width + x as usize]).filter(|n| n.far <= HALF) };
    let turn = frame as f32 / FRAMES as f32 * 5.0;
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            if let Some(n) = at(x, y) {
                picture.put(x, y, surface(n, turn, grain(x, y)), 1.0);
            } else if let Some(n) = (1..=LEGS).find_map(|up| at(x, y - up)) {
                let post = n.along % 28.0 < 4.0;
                picture.put(x, y, SIDE[!post as usize], 1.0);
            } else if (LEGS + 1..=LEGS + 3).any(|up| at(x, y - up).is_some()) {
                picture.put(x, y, GAP, 0.3);
            }
        }
    }
    picture
}

fn surface(n: Near, turn: f32, grain: f32) -> Rgb {
    if n.far > HALF - 0.9 {
        return OUTLINE;
    }
    if n.far > RAIL {
        let screw = n.along % 28.0 < 1.6 && n.far < HALF - 1.8;
        return if screw { COPPER[2] } else { WOOD[if n.lit > 0.0 { 2 } else { (grain > 0.25) as usize }] };
    }
    let on = n.along % ROLLER;
    if on > 5.0 || n.far > RAIL - 0.8 {
        return GAP;
    }
    // A bright line runs over each roller while it turns.
    let shine = (on - turn).rem_euclid(5.0);
    match () {
        _ if shine < 1.0 => COPPER[3],
        _ if !(0.9..4.1).contains(&on) => COPPER[0],
        _ if shine < 2.4 => COPPER[2],
        _ => COPPER[1],
    }
}
