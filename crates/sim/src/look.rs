//! What the player looks like, and how a picture of that comes together from the layers in `assets/wardrobe/` (`art/wardrobe.py`).

use coffee_text::{self as text, tr};
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    pixels::{Tone, tone},
    rng::Rng,
};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Body,
    Hair,
    HairColour,
    Face,
    Skin,
    Outfit,
    Shirt,
    Second,
    Trousers,
}

/// In the order of `BODIES`, `HAIRS`, `FACES` and `OUTFITS` in `art/wardrobe.py`.
const BODIES: [&str; 2] = ["Woman", "Man"];
const HAIRS: [&str; 9] = ["Bun", "Short", "Long", "Waves", "Ponytail", "Curls", "Braids", "Spikes", "Buzz cut"];
const FACES: [&str; 4] = ["Plain", "Glasses", "Beard", "Freckles"];
const OUTFITS: [&str; 4] = ["Apron", "Jumper", "Dungarees", "Dress"];
/// Hairstyles from here on have to be learned.
const FREE_HAIRS: usize = 5;

/// From dark to light.
const HAIR: [[u32; 4]; 10] = [
    [0x3a1c26, 0x5e2c2c, 0x8a4532, 0xb96a3e],
    [0x1c1a2b, 0x2c2a40, 0x45425f, 0x6a6788],
    [0x32201f, 0x4f3129, 0x704738, 0x94654a],
    [0x8a5a2c, 0xc08a3a, 0xe6b95a, 0xf8e08c],
    [0x6b2418, 0xa63c20, 0xd5622c, 0xf29550],
    [0x5b5a70, 0x85849a, 0xb2b1c0, 0xdddce4],
    [0x8d8ba2, 0xbab9c8, 0xdedde6, 0xfafafa],
    [0x7c2f5e, 0xb34d84, 0xde7aa9, 0xf7b2cc],
    [0x24386b, 0x35589a, 0x5686c4, 0x8cb8e4],
    [0x1f4a42, 0x2f7059, 0x4f9c70, 0x86c98f],
];
/// From dark to light, then the cheeks.
const SKIN: [[u32; 5]; 5] = [
    [0x8f4a40, 0xd98c66, 0xf5bd92, 0xffdcb8, 0xe58f7a],
    [0x8a4a3a, 0xc97f58, 0xe8ae80, 0xf7cda2, 0xd98468],
    [0x7a4334, 0xb97348, 0xcf8c5c, 0xdfa06c, 0xb97348],
    [0x4d2a25, 0x7f4a34, 0x935a3f, 0xa86a48, 0x7f4a34],
    [0x3b1e20, 0x5a2d28, 0x70402f, 0x8a5540, 0x68392f],
];
const CLOTH: [u32; 10] = [0x2f8580, 0xc2443f, 0xd98a3c, 0xe8c25a, 0x5f9150, 0x3f72a8, 0x6f5a9c, 0xd2749a, 0xefe6d2, 0x565269];
/// The cream of the old apron comes first.
const SECOND: [u32; 10] = [0xfbeccb, 0x2f8580, 0xc2443f, 0xd98a3c, 0xe8c25a, 0x5f9150, 0x3f72a8, 0x6f5a9c, 0xe39ab4, 0x4a4660];
const TROUSERS: [u32; 8] = [0x3d5a94, 0x4a3b5c, 0x5a4a42, 0x8a6a45, 0x4f6a4a, 0x7a3b44, 0x3f4552, 0xb9a585];

/// The first look has a zero for everything.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Look(BTreeMap<Part, u8>);

impl Part {
    pub const ALL: [Self; 9] = [Self::Body, Self::Hair, Self::HairColour, Self::Face, Self::Skin, Self::Outfit, Self::Shirt, Self::Second, Self::Trousers];

    fn names(self) -> &'static [&'static str] {
        match self {
            Self::Body => &BODIES,
            Self::Hair => &HAIRS,
            Self::Face => &FACES,
            Self::Outfit => &OUTFITS,
            _ => &[],
        }
    }

    pub fn len(self) -> usize {
        match self {
            Self::HairColour => HAIR.len(),
            Self::Skin => SKIN.len(),
            Self::Shirt => CLOTH.len(),
            Self::Second => SECOND.len(),
            Self::Trousers => TROUSERS.len(),
            _ => self.names().len(),
        }
    }

    pub fn is_colour(self) -> bool {
        self.names().is_empty()
    }

    /// The colour of a choice, if it is one.
    pub fn colour(self, choice: usize) -> Option<Tone> {
        let hex = match self {
            Self::HairColour => HAIR[choice][2],
            Self::Skin => SKIN[choice][3],
            Self::Shirt => CLOTH[choice],
            Self::Second => SECOND[choice],
            Self::Trousers => TROUSERS[choice],
            _ => return None,
        };
        Some(tone(hex))
    }
}

fn shade(hex: u32, k: f32) -> Tone {
    tone(hex).map(|v| (v as f32 * k).min(255.0) as u8)
}

impl Look {
    pub fn get(&self, part: Part) -> usize {
        self.0.get(&part).map_or(0, |&choice| (choice as usize).min(part.len() - 1))
    }

    pub fn set(&mut self, part: Part, choice: usize) {
        self.0.insert(part, choice as u8);
    }

    pub fn turn(&mut self, part: Part, by: i32, all_hairs: bool) {
        let len = if part == Part::Hair && !all_hairs { FREE_HAIRS } else { part.len() };
        self.set(part, (self.get(part) as i32 + by).rem_euclid(len as i32) as usize);
    }

    pub fn is_secret(&self) -> bool {
        self.get(Part::Hair) >= FREE_HAIRS
    }

    pub fn surprise(&mut self, rng: &mut Rng, all_hairs: bool) {
        for part in Part::ALL {
            self.set(part, rng.index(if part == Part::Hair && !all_hairs { FREE_HAIRS } else { part.len() }));
        }
        if BODIES[self.get(Part::Body)] == "Woman" && FACES[self.get(Part::Face)] == "Beard" {
            self.set(Part::Face, 0);
        }
    }

    pub fn name(&self, part: Part) -> &'static str {
        part.names().get(self.get(part)).map_or("", |key| text::name("look", key))
    }

    /// What the colours of an outfit are for.
    pub fn title(&self, part: Part) -> &'static str {
        match (part, self.get(Part::Outfit)) {
            (Part::Body, _) => tr!("look-body"),
            (Part::Hair, _) => tr!("look-hair"),
            (Part::HairColour, _) => tr!("look-hair-colour"),
            (Part::Face, _) => tr!("look-face"),
            (Part::Skin, _) => tr!("look-skin"),
            (Part::Outfit, _) => tr!("look-outfit"),
            (Part::Shirt, 1) => tr!("look-jumper"),
            (Part::Shirt, 3) => tr!("look-dress"),
            (Part::Shirt, _) => tr!("look-shirt"),
            (Part::Second, 0) => tr!("look-apron"),
            (Part::Second, 1) => tr!("look-stripes"),
            (Part::Second, _) => tr!("look-trimmings"),
            (Part::Trousers, 2) => tr!("look-dungarees"),
            (Part::Trousers, 3) => tr!("look-stockings"),
            (Part::Trousers, _) => tr!("look-trousers"),
        }
    }

    /// The pictures that lie on top of each other, the lowest first.
    pub fn layers(&self) -> Vec<String> {
        let mut layers = vec![format!("{}_{}", self.get(Part::Body), self.get(Part::Outfit))];
        if self.get(Part::Face) > 0 {
            layers.push(format!("face_{}", self.get(Part::Face)));
        }
        layers.push(format!("hair_{}", self.get(Part::Hair)));
        layers
    }

    /// Colours for `ROLES` in `art/wardrobe.py`, without those of the tool.
    pub fn colours(&self) -> Vec<Tone> {
        let [_, dark, hair, light] = HAIR[self.get(Part::HairColour)];
        let [deep, dim, soft, skin, cheek] = SKIN[self.get(Part::Skin)];
        let (shirt, second, trousers) = (CLOTH[self.get(Part::Shirt)], SECOND[self.get(Part::Second)], TROUSERS[self.get(Part::Trousers)]);
        [HAIR[self.get(Part::HairColour)][0], dark, hair, light, 0x8f2a35, 0xc2443f, 0xe5735a, deep, dim, soft, skin, cheek]
            .map(tone)
            .into_iter()
            .chain([0.72, 1.0, 1.2].map(|k| shade(shirt, k)))
            .chain([0.6, 0.88, 0.8, 1.0].map(|k| shade(second, k)))
            .chain([0.75, 1.0, 1.25].map(|k| shade(trousers, k)))
            .collect()
    }
}

/// Lays pictures of numbers on top of each other and gives every number its colour. All of them have four bytes per pixel, the first is the number.
pub fn dress(layers: &[&[u8]], palette: &[Tone]) -> Vec<u8> {
    let mut picture = vec![0; layers.first().map_or(0, |l| l.len())];
    for layer in layers {
        for (to, from) in picture.chunks_exact_mut(4).zip(layer.chunks_exact(4)).filter(|(_, from)| from[3] > 0) {
            let [r, g, b] = palette[from[0] as usize];
            to.copy_from_slice(&[r, g, b, from[3]]);
        }
    }
    picture
}

/// Blurs along rows and columns. Beyond the edge the picture is mirrored.
fn soften(values: &[f32], width: usize, sigma: f32) -> Vec<f32> {
    let reach = (4.0 * sigma + 0.5) as i32;
    let weights: Vec<f32> = (-reach..=reach).map(|i| (-0.5 * (i as f32 / sigma).powi(2)).exp()).collect();
    let sum: f32 = weights.iter().sum();
    let height = values.len() / width;
    let mirrored = |i: i32, len: usize| {
        let i = i.rem_euclid(2 * len as i32) as usize;
        if i < len { i } else { 2 * len - 1 - i }
    };
    let pass = |from: &[f32], place: &dyn Fn(usize, usize, i32) -> usize| -> Vec<f32> {
        (0..from.len()).map(|i| (-reach..=reach).zip(&weights).map(|(d, w)| from[place(i % width, i / width, d)] * w).sum::<f32>() / sum).collect()
    };
    let columns = pass(values, &|x, y, d| mirrored(y as i32 + d, height) * width + x);
    pass(&columns, &|x, y, d| y * width + mirrored(x as i32 + d, width))
}

/// How far every solid pixel is from the next empty one. Around the picture everything is empty.
fn inside(solid: &[bool], width: usize) -> Vec<f32> {
    let height = solid.len() / width;
    let mut column = vec![0.0_f32; solid.len()];
    for x in 0..width {
        let mut gap = 0.0;
        for y in 0..height {
            gap = if solid[y * width + x] { gap + 1.0 } else { 0.0 };
            column[y * width + x] = gap;
        }
        gap = 0.0;
        for y in (0..height).rev() {
            gap = if solid[y * width + x] { gap + 1.0 } else { 0.0 };
            column[y * width + x] = column[y * width + x].min(gap);
        }
    }
    let near = |x: usize, y: usize| {
        let edge = (x + 1).min(width - x) as f32;
        let row = &column[y * width..][..width];
        row.iter().enumerate().map(|(i, down)| (i as f32 - x as f32).powi(2) + down * down).fold(edge * edge, f32::min).sqrt()
    };
    (0..solid.len()).map(|i| if solid[i] { near(i % width, i / width) } else { 0.0 }).collect()
}

/// Which way the pixels of a sheet face and how high they are, for the light. The same as `frame` in `art/relief.py`.
pub fn relief(sheet: &[u8], width: usize, frame: usize) -> Vec<u8> {
    let height = sheet.len() / 4 / width;
    let foot = (0..height).rev().find(|y| sheet[y * width * 4..][..width * 4].chunks_exact(4).any(|p| p[3] > 127)).unwrap_or(height - 1);
    let mut relief = vec![0; sheet.len()];
    for left in (0..width).step_by(frame) {
        let place = |i: usize| ((i / frame) * width + left + i % frame) * 4;
        let pixels: Vec<&[u8]> = (0..frame * height).map(|i| &sheet[place(i)..][..4]).collect();
        let solid: Vec<bool> = pixels.iter().map(|p| p[3] > 127).collect();
        let depth = inside(&solid, frame);
        let reach = depth.iter().copied().fold(4.0, f32::max);
        let round: Vec<f32> = depth.iter().map(|d| (1.0 - (1.0 - d / reach).powi(2)).max(0.0).sqrt() * reach * 0.8).collect();
        let light: Vec<f32> = pixels.iter().zip(&solid).map(|(p, s)| if *s { (p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) / 255.0 } else { 0.0 }).collect();
        let (light, share) = (soften(&light, frame, 0.7), soften(&solid.iter().map(|&s| s as u8 as f32).collect::<Vec<_>>(), frame, 0.7));
        let surface: Vec<f32> = soften(&round, frame, 1.2).into_iter().zip(light.into_iter().zip(share)).map(|(r, (l, s))| r + l / s.max(0.05) * 3.2).collect();
        let slope = |at: usize, len: usize, value: &dyn Fn(usize) -> f32| {
            let (a, b) = (at.saturating_sub(1), (at + 1).min(len - 1));
            (value(b) - value(a)) / (b - a) as f32
        };
        for i in (0..solid.len()).filter(|&i| solid[i]) {
            let (x, y) = (i % frame, i / frame);
            let right = slope(x, frame, &|x| surface[y * frame + x]);
            let down = slope(y, height, &|y| surface[y * frame + x]);
            let length = (right * right + down * down + 1.0).sqrt();
            let byte = |v: f32| (v * 127.0 + 128.0).round_ties_even().clamp(0.0, 255.0) as u8;
            let up = (down / length * 0.9 + 0.22).clamp(-1.0, 1.0);
            relief[place(i)..][..4].copy_from_slice(&[byte(-right / length), byte(up), foot.saturating_sub(y).min(255) as u8, 255]);
        }
    }
    relief
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_look_has_its_pictures_and_colours() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/wardrobe");
        for part in [Part::Body, Part::Outfit, Part::Face, Part::Hair] {
            for body in 0..BODIES.len() {
                for choice in 0..part.len() {
                    let mut look = Look::default();
                    look.set(Part::Body, body);
                    look.set(part, choice);
                    for layer in look.layers() {
                        for sheet in ["player", "axe", "pick"] {
                            assert!(std::path::Path::new(&format!("{folder}/{sheet}_{layer}.png")).exists(), "{sheet}_{layer}");
                        }
                    }
                    assert_eq!(look.colours().len(), 22);
                }
            }
        }
    }

    #[test]
    fn secret_hairstyles_are_only_offered_to_those_who_know_them() {
        let mut look = Look::default();
        let mut seen = |all: bool| (0..HAIRS.len()).any(|_| { look.turn(Part::Hair, 1, all); look.is_secret() });
        assert!(!seen(false) && seen(true));
    }

    #[test]
    fn depth_is_the_way_to_the_nearest_gap() {
        let solid: Vec<bool> = (0..49).map(|i| i != 24).collect();
        let depth = inside(&solid, 7);
        assert_eq!((depth[24], depth[23], depth[0]), (0.0, 1.0, 1.0));
        assert!((depth[16] - 2.0_f32.sqrt()).abs() < 1e-6);
    }
}
