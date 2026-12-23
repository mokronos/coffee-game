//! Hammering a glowing bar into shape. Metal never disappears: what is pushed away in one place swells up beside it.

use crate::{
    gear::{Gear, Metal, Part},
    pixels::{Picture, Tone, blend, dither, tone},
};

/// Slices along the bar.
pub const SLICES: usize = 64;
/// Seconds until the hammer is all the way up.
const RAISE: f32 = 0.45;
/// How far the face of the hammer reaches to each side, in slices.
const FACE: f32 = 4.2;
/// How deep the best blow goes.
const POWER: f32 = 0.55;
/// The share of the metal that swells up beside the hammer.
const SWELLING: f32 = 0.3;
/// A shape this close to the chalk line is perfect.
const NEAR: f32 = 0.06;
/// How much heat above the first glow makes the metal as soft as it gets.
const SOFTENING: f32 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    /// It gave way.
    Soft,
    /// It hardly moved.
    Stiff,
    /// It rang like a bell and got a crack.
    Cold,
}

#[derive(Clone, Debug)]
pub struct Forge {
    pub part: Part,
    pub metal: Metal,
    /// How hot the fire is.
    pub fire: f32,
    pub thick: [f32; SLICES],
    pub heat: [f32; SLICES],
    /// Where the hammer hangs, from 0 to 1.
    pub at: f32,
    /// How far it is raised, from 0 to 1.
    pub raised: f32,
    pub cracks: Vec<f32>,
    /// What has burned away, from 0 to 1.
    pub burned: f32,
    pub blows: u32,
    goal: [f32; SLICES],
    /// How far the bar was from its goal before the first blow.
    raw: f32,
}

/// The share of the metal that is in the wrong place.
fn difference(thick: &[f32; SLICES], goal: &[f32; SLICES]) -> f32 {
    thick.iter().zip(goal).map(|(a, b)| (a - b).abs()).sum::<f32>() / goal.iter().sum::<f32>()
}

impl Forge {
    pub fn new(part: Part, metal: Metal, fire: f32) -> Self {
        let place = |i: usize| (i as f32 + 0.5) / SLICES as f32;
        let goal: [f32; SLICES] = std::array::from_fn(|i| part.outline(place(i)));
        let (from, to) = (SLICES / 5, SLICES - SLICES / 5);
        let block = goal.iter().sum::<f32>() / (to - from) as f32;
        let thick = std::array::from_fn(|i| if (from..to).contains(&i) { block } else { 0.0 });
        let raw = difference(&thick, &goal);
        Self { part, metal, fire, thick, raw, heat: [0.05; SLICES], at: 0.5, raised: 0.0, cracks: Vec::new(), burned: 0.0, blows: 0, goal }
    }

    fn slice(&self) -> usize {
        ((self.at * SLICES as f32) as usize).min(SLICES - 1)
    }

    pub fn warmth(&self) -> f32 {
        let (sum, count) = self.thick.iter().zip(&self.heat).filter(|(t, _)| **t > 0.0).fold((0.0, 0), |(s, n), (_, h)| (s + h, n + 1));
        sum / count as f32
    }

    pub fn is_burning(&self) -> bool {
        self.warmth() > self.metal.glow().1
    }

    /// From 0 for stiff to 1 for as soft as it gets.
    fn softness(&self, slice: usize) -> f32 {
        ((self.heat[slice] - self.metal.glow().0) / SOFTENING).clamp(0.0, 1.0)
    }

    /// Lets time pass. Returns a blow when the hammer is let go.
    pub fn advance(&mut self, dt: f32, in_fire: bool, lift: bool) -> Option<Blow> {
        let old = self.heat;
        for i in 0..SLICES {
            let side = |j: usize| if self.thick[j] > 0.0 { old[j] } else { old[i] };
            let flow = side(i.saturating_sub(1)) + side((i + 1).min(SLICES - 1)) - 2.0 * old[i];
            // The middle of the fire is the hottest.
            let near = 1.0 - 0.1 * (2.0 * i as f32 / SLICES as f32 - 1.0).powi(2);
            let change = if in_fire { (self.fire * near - old[i]) * 0.42 } else { -(old[i] - 0.05) * (0.035 + 0.05 * old[i].powi(3)) };
            self.heat[i] = old[i] + (change + 4.0 * flow) * dt;
        }
        if self.is_burning() {
            self.burned = (self.burned + 0.09 * dt).min(1.0);
        }
        if lift && !in_fire {
            self.raised = (self.raised + dt / RAISE).min(1.0);
            return None;
        }
        let force = std::mem::take(&mut self.raised);
        (force > 0.12 && !in_fire).then(|| self.strike(force))
    }

    fn strike(&mut self, force: f32) -> Blow {
        self.blows += 1;
        let middle = self.slice();
        let soft = self.softness(middle);
        let face = |i: usize| (1.0 - ((i as f32 - middle as f32) / FACE).powi(2)).max(0.0);
        let mut moved = 0.0;
        for i in 0..SLICES {
            let taken = POWER * force * soft * face(i) * (self.thick[i] - 0.12).clamp(0.0, 1.0);
            self.thick[i] -= taken;
            moved += taken;
        }
        // It takes the easier way: towards the end with less metal in front of it.
        let weight = |row: &[f32]| row.iter().sum::<f32>() + 1.0;
        let (left, right) = (weight(&self.thick[..middle]), weight(&self.thick[middle + 1..]));
        let to_left = match (self.thick[0] == 0.0, self.thick[SLICES - 1] == 0.0) {
            (true, false) => 1.0,
            (false, true) => 0.0,
            _ => right / (left + right),
        };
        self.spread(middle, -1, moved * to_left);
        self.spread(middle, 1, moved * (1.0 - to_left));
        for i in 0..SLICES {
            self.heat[i] -= 0.015 * force * face(i);
        }
        if self.heat[middle] < 0.8 * self.metal.glow().0 && self.thick[middle] > 0.0 {
            if force > 0.6 {
                self.cracks.push(self.at);
            }
            return Blow::Cold;
        }
        if soft < 0.25 { Blow::Stiff } else { Blow::Soft }
    }

    /// Some of what is pushed away swells up beside the hammer, the rest makes the bar longer.
    fn spread(&mut self, from: usize, side: i32, metal: f32) {
        let on = |i: i32| (0..SLICES as i32).contains(&i).then_some(i as usize);
        let beside: Vec<usize> = (1..=4).filter_map(|step| on(from as i32 + side * (FACE as i32 + step))).filter(|&i| self.thick[i] > 0.0).collect();
        let end = if side < 0 { 0 } else { SLICES - 1 };
        let mut rest = metal;
        if !beside.is_empty() {
            rest = if self.thick[end] > 0.0 { 0.0 } else { (1.0 - SWELLING) * metal };
            beside.iter().for_each(|&i| self.thick[i] += (metal - rest) / beside.len() as f32);
        }
        let mut tip = from;
        while let Some(next) = on(tip as i32 + side).filter(|&i| self.thick[i] > 0.0) {
            tip = next;
        }
        // The end gets as thick as the metal behind it, then the next slice begins.
        while rest > 0.0 && tip != end {
            let behind = self.thick[(tip as i32 - side).clamp(0, SLICES as i32 - 1) as usize];
            let more = (behind - self.thick[tip]).clamp(0.0, rest);
            self.thick[tip] += more;
            rest -= more;
            if rest > 0.0 {
                let next = (tip as i32 + side) as usize;
                self.heat[next] = self.heat[tip];
                tip = next;
            }
        }
        self.thick[tip] += rest;
    }

    /// How much it looks like what it should become, from 0 to 1.
    pub fn likeness(&self) -> f32 {
        let left = (difference(&self.thick, &self.goal) - NEAR).max(0.0) / (self.raw - NEAR);
        (1.0 - left.powf(1.4)).clamp(0.0, 1.0)
    }

    pub fn score(&self) -> f32 {
        self.likeness() * (1.0 - 0.05 * self.cracks.len() as f32).max(0.3) * (1.0 - self.burned)
    }

    pub fn finish(&self) -> Gear {
        Gear { metal: self.metal, quality: self.score() }
    }

    /// Where it is thicker than it should be, and by how much.
    pub fn excess(&self, k: f32) -> f32 {
        let i = ((k * SLICES as f32) as usize).min(SLICES - 1);
        self.thick[i] - self.goal[i]
    }

    fn color(&self, heat: f32, level: f32, x: i32, y: i32) -> Tone {
        let cold: &[Tone] = match self.metal {
            Metal::Copper => &[tone(0x5c2a24), tone(0x94452a), tone(0xcc6b2f), tone(0xea9a3e)],
            Metal::Iron => &[tone(0x332f42), tone(0x4c485e), tone(0x7c879c), tone(0xb0bccb)],
            Metal::Star => &[tone(0x26345c), tone(0x3d5a94), tone(0x7fa8d8), tone(0xd6e6fb)],
        };
        const GLOW: [Tone; 6] = [tone(0x5c1a2b), tone(0xa32a24), tone(0xd9431f), tone(0xf58a25), tone(0xffd34d), tone(0xfff6c2)];
        let glow = (heat - 0.25) / 1.1 + 0.12 * (level - 0.5);
        blend(dither(cold, level, x, y), dither(&GLOW, glow, x, y), ((heat - 0.18) * 4.0).clamp(0.0, 1.0))
    }

    /// Paints the bar lying on the anvil, and the chalk line it should reach.
    pub fn paint(&self, data: &mut [u8]) {
        let mut picture = Picture::cleared(data, SIZE[0]);
        let floor = SIZE[1] as i32 - 1;
        let value = |row: &[f32; SLICES], x: i32| {
            let at = (x as f32 / SIZE[0] as f32 * SLICES as f32 - 0.5).clamp(0.0, SLICES as f32 - 1.0);
            let i = at as usize;
            let (a, b) = (row[i], row[(i + 1).min(SLICES - 1)]);
            if a == 0.0 || b == 0.0 { row[at.round() as usize] } else { a + (b - a) * at.fract() }
        };
        for x in 0..SIZE[0] as i32 {
            let height = (value(&self.thick, x) * TALL).round() as i32;
            let heat = value(&self.heat, x);
            for up in 0..height {
                let level = match height - up {
                    1 => 1.0,
                    2 => 0.8,
                    _ if up < 2 => 0.1,
                    _ => 0.35 + 0.3 * up as f32 / height as f32,
                };
                let edge = up == height - 1 || up == 0;
                let color = self.color(heat, level, x, up);
                picture.put(x, floor - up, if edge && heat < 0.3 { blend(color, tone(0x2b1a24), 0.35) } else { color });
            }
            let goal = (value(&self.goal, x) * TALL).round() as i32;
            if x % 6 < 4 {
                picture.put(x, floor - goal, tone(0xfff4dc));
            }
        }
        for (n, &at) in self.cracks.iter().enumerate() {
            let x = (at * SIZE[0] as f32) as i32 + (n as i32 * 7) % 9 - 4;
            let height = (value(&self.thick, x) * TALL) as i32;
            for step in 0..(height * 2 / 3) {
                picture.put(x + (step / 3 + n as i32) % 3, floor - height + 1 + step, tone(0x1f1c2b));
            }
        }
    }
}

/// The painted picture, and how high a thickness of 1 is in it.
pub const SIZE: [usize; 2] = [256, 76];
pub const TALL: f32 = 36.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{gear::fire, material::Material};

    /// Heats the bar whenever it gets too stiff and always strikes where there is most to move.
    fn smith(part: Part, metal: Metal, fuel: Material) -> Forge {
        let mut forge = Forge::new(part, metal, fire(fuel));
        let dt = 1.0 / 60.0;
        while forge.blows < 60 && forge.likeness() < 0.93 {
            let (soft, burn) = metal.glow();
            let enough = (soft + SOFTENING * 0.9).min(burn - 0.05);
            if forge.warmth().min(forge.heat[forge.slice()]) < soft + 0.06 {
                for _ in 0..600 {
                    if forge.warmth() < enough {
                        forge.advance(dt, true, false);
                    }
                }
            }
            let most = (0..SLICES).max_by(|&a, &b| {
                let over = |i: usize| (0..SLICES).filter(|j| j.abs_diff(i) < 3).map(|j| forge.thick[j] - forge.goal[j]).sum::<f32>();
                over(a).total_cmp(&over(b))
            });
            forge.at = (most.unwrap() as f32 + 0.5) / SLICES as f32;
            let lift = if forge.excess(forge.at) > 0.25 { 27 } else { 12 };
            (0..lift).for_each(|_| _ = forge.advance(dt, false, true));
            forge.advance(dt, false, false);
        }
        forge
    }

    #[test]
    fn a_good_smith_gets_every_shape() {
        for part in Part::ALL {
            for (metal, fuel) in Metal::ALL.into_iter().zip([Material::Wood, Material::Ironbark, Material::Moonwood]) {
                let forge = smith(part, metal, fuel);
                assert!(forge.score() > 0.75 && forge.blows <= 60, "{part:?} {metal:?}: {} after {} blows with {} cracks and {} burned", forge.score(), forge.blows, forge.cracks.len(), forge.burned);
            }
        }
    }

    #[test]
    fn metal_neither_appears_nor_vanishes() {
        let forge = smith(Part::Axe, Metal::Copper, Material::Wood);
        let sum = |row: &[f32]| row.iter().sum::<f32>();
        assert!((sum(&forge.thick) - sum(&forge.goal)).abs() < 0.05);
    }

    #[test]
    fn a_weak_fire_does_not_move_a_hard_metal() {
        for (metal, fuel) in [(Metal::Iron, Material::Wood), (Metal::Star, Material::Ironbark)] {
            let forge = smith(Part::Axe, metal, fuel);
            assert!(forge.score() < 0.45, "{metal:?} {}", forge.score());
        }
    }
}
