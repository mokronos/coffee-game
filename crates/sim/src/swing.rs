//! Axe and pickaxe: swing back, let go at the right moment, and walk to where it gives way.

use serde::{Deserialize, Serialize};

use crate::{material::Material, rng::Rng};

/// Seconds until the tool is all the way back, for somebody without a streak.
const DRAW: f32 = 0.55;
/// How long it stays there before the arms get tired.
const STILL: f32 = 0.14;
/// How much longer an oiled axe or a practised hand stays there.
const STEADY: f32 = 0.08;
const STREAK_PACE: f32 = 0.09;
const LONGEST_STREAK: u32 = 5;
/// Blows on the same soft spot until it moves.
const SOFT_FOR: u32 = 2;
/// How likely a rock hides a crystal on any day.
const CRYSTALS: f32 = 0.35;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    /// Let go too early.
    Glancing,
    Plain,
    /// Let go on the glint: it strikes twice.
    Double,
}

/// A tool on its way back over the shoulder.
#[derive(Clone, Copy, Debug)]
pub struct Arm {
    time: f32,
    pace: f32,
    still: f32,
}

impl Arm {
    pub fn new(streak: u32, steady: bool) -> Self {
        Self { time: 0.0, pace: 1.0 + STREAK_PACE * streak.min(LONGEST_STREAK) as f32, still: STILL + if steady { STEADY } else { 0.0 } }
    }

    pub fn raise(&mut self, dt: f32) {
        self.time += dt;
    }

    /// How far back it is, from 0 to 1.
    pub fn drawn(&self) -> f32 {
        (self.time * self.pace / DRAW).min(1.0)
    }

    pub fn glints(&self) -> bool {
        let still = self.time - DRAW / self.pace;
        (0.0..self.still).contains(&still)
    }

    /// The arms sink after the glint, from 0 to 1.
    pub fn tired(&self) -> f32 {
        ((self.time - DRAW / self.pace - self.still) / 0.5).clamp(0.0, 1.0)
    }

    pub fn blow(&self) -> Blow {
        match () {
            _ if self.glints() => Blow::Double,
            _ if self.drawn() < 1.0 => Blow::Glancing,
            _ => Blow::Plain,
        }
    }
}

/// Where somebody stands around the tree or rock.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Front,
    Behind,
    Left,
    Right,
}

/// The soft spot stays where it can be seen.
const VISIBLE: [Side; 3] = [Side::Front, Side::Left, Side::Right];

/// What a tree or a rock does to a blade.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    pub health: f32,
    /// Taken off the force of every blow. What is left goes in.
    pub hardness: f32,
    /// How much of a cut closes again every second.
    pub healing: f32,
}

impl Grain {
    pub fn of(material: Material) -> Self {
        let (health, hardness, healing) = match material {
            Material::Ironbark | Material::Iron => (26.0, 5.4, 0.9),
            // It breaks clean or not at all.
            Material::Crystal => (18.0, 5.4, 0.0),
            Material::Moonwood | Material::Skystone => (40.0, 12.0, 1.8),
            _ => (16.0, 0.0, 0.0),
        };
        Self { health, hardness, healing }
    }
}

impl Grain {
    /// Whether a tool with this edge leaves a mark at all, if the blow is a good one.
    pub fn yields_to(self, edge: f32) -> bool {
        4.0 * edge > self.hardness
    }
}

/// How a blow landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub soft: bool,
    /// The blade jumped back and left nothing.
    pub bounced: bool,
}

/// A tree or a rock that is being worked on.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Block {
    pub soft: Side,
    /// Blows it took from the front, from behind, from the left and from the right.
    pub cuts: [u32; 4],
    pub streak: u32,
    pub crystal: bool,
    grain: Grain,
    health: f32,
    on_soft: u32,
    blows: u32,
    doubles: u32,
    last: Blow,
    rng: Rng,
}

impl Block {
    pub fn new(seed: u64, grain: Grain, crystal: bool) -> Self {
        let mut rng = Rng::new(seed);
        Self { soft: rng.choose(&VISIBLE), cuts: [0; 4], streak: 0, crystal, grain, health: grain.health, on_soft: 0, blows: 0, doubles: 0, last: Blow::Plain, rng }
    }

    /// Sap and pressure close what is left open.
    pub fn rest(&mut self, dt: f32) {
        self.health = (self.health + self.grain.healing * dt).min(self.grain.health);
        if self.damage() == 0.0 {
            self.cuts = [0; 4];
        }
    }

    pub fn strike(&mut self, arm: &Arm, from: Side, edge: f32) -> Hit {
        let blow = arm.blow();
        let soft = from == self.soft && blow != Blow::Glancing;
        let force = match blow {
            Blow::Glancing => 0.4 + arm.drawn(),
            Blow::Plain => 2.2 - 0.7 * arm.tired(),
            Blow::Double => 4.0,
        };
        let bite = force * edge * if soft { 1.4 } else { 1.0 } - self.grain.hardness;
        self.health -= bite.max(0.0);
        self.last = blow;
        self.blows += 1;
        self.cuts[from as usize] += (bite > 0.0) as u32;
        if blow == Blow::Double {
            self.streak += 1;
            self.doubles += 1;
        } else {
            self.streak = 0;
        }
        if soft {
            self.on_soft += 1;
            if self.on_soft == SOFT_FOR {
                self.on_soft = 0;
                let others: Vec<Side> = VISIBLE.into_iter().filter(|&s| s != self.soft).collect();
                self.soft = self.rng.choose(&others);
            }
        }
        Hit { soft, bounced: bite <= 0.0 }
    }

    /// From 0 for untouched to 1 for done.
    pub fn damage(&self) -> f32 {
        (1.0 - self.health / self.grain.health).clamp(0.0, 1.0)
    }

    pub fn is_done(&self) -> bool {
        self.health <= 0.0
    }

    /// The share of blows that were let go on the glint.
    pub fn score(&self) -> f32 {
        self.doubles as f32 / self.blows.max(1) as f32
    }

    /// Stone, ore and crystal. A crystal only stays whole if the last blow was a clean one, or the hands are soft.
    pub fn ore(&self, gentle: bool) -> (u32, u32, u32) {
        let whole = self.crystal && (gentle || self.last == Blow::Double);
        (2, 1 + (2.0 * self.score()).round() as u32, whole as u32)
    }
}

/// Whether a rock hides a crystal on a day.
pub fn has_crystal(rock: usize, day: u32) -> bool {
    Rng::new((rock as u64 + 1) * 0x9e37_79b9 + day as u64 * 0x5851_f42d).unit() < CRYSTALS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swing(streak: u32, seconds: f32) -> Arm {
        let mut arm = Arm::new(streak, false);
        arm.raise(seconds);
        arm
    }

    fn blows(seconds: f32, follow: bool) -> u32 {
        let mut block = Block::new(5, Grain::of(Material::Wood), false);
        while !block.is_done() {
            let from = if follow { block.soft } else { Side::Behind };
            block.strike(&swing(0, seconds), from, 1.0);
        }
        block.blows
    }

    #[test]
    fn good_timing_and_the_soft_spot_save_blows() {
        assert_eq!([0.05, 0.6, 0.8].map(|s| swing(0, s).blow()), [Blow::Glancing, Blow::Double, Blow::Plain]);
        let (tapping, late, clean, clever) = (blows(0.05, false), blows(0.8, false), blows(0.6, false), blows(0.6, true));
        assert!(clever < clean && clean < late && late < tapping, "{clever} {clean} {late} {tapping}");
        assert!(tapping > 25 && clever == 3);
    }

    #[test]
    fn a_streak_is_faster_and_a_miss_ends_it() {
        assert_eq!((swing(5, 0.42).blow(), swing(0, 0.42).blow()), (Blow::Double, Blow::Glancing));
        let mut block = Block::new(1, Grain::of(Material::Wood), false);
        block.strike(&swing(0, 0.6), Side::Front, 1.0);
        assert_eq!(block.streak, 1);
        block.strike(&swing(1, 0.1), Side::Front, 1.0);
        assert_eq!(block.streak, 0);
    }

    #[test]
    fn a_crystal_needs_a_clean_last_blow() {
        let mut block = Block::new(1, Grain::of(Material::Copper), true);
        block.strike(&swing(0, 0.6), Side::Front, 10.0);
        assert_eq!(block.ore(false), (2, 3, 1));
        block.strike(&swing(0, 0.9), Side::Front, 10.0);
        assert_eq!((block.ore(false).2, block.ore(true).2), (0, 1));
        let found = (0..1000).filter(|&day| has_crystal(3, day)).count();
        assert!((280..420).contains(&found), "{found}");
    }

    /// Blows until it gives in, by somebody who needs `pace` seconds for each and always walks to the soft spot.
    fn work(material: Material, edge: f32, seconds: f32) -> Option<u32> {
        let mut block = Block::new(9, Grain::of(material), false);
        for blows in 1..200 {
            let arm = swing(block.streak, seconds / (1.0 + STREAK_PACE * block.streak.min(LONGEST_STREAK) as f32));
            let from = block.soft;
            block.strike(&arm, from, edge);
            if block.is_done() {
                return Some(blows);
            }
            block.rest(seconds + 0.4);
        }
        None
    }

    #[test]
    fn hard_things_defeat_a_weak_tool_even_in_perfect_hands() {
        use crate::gear::{Gear, Metal, edge};
        let [old, copper, iron, star] = [None, Some(Metal::Copper), Some(Metal::Iron), Some(Metal::Star)].map(|metal| edge(metal.map(|metal| Gear { metal, quality: 0.8 })));
        let (clean, late) = (0.6, 0.8);
        assert_eq!(work(Material::Ironbark, old, clean), None);
        assert_eq!(work(Material::Moonwood, copper, clean), None);
        let hard = [copper, iron, star].map(|edge| work(Material::Ironbark, edge, clean).unwrap());
        assert!(hard[0] > hard[1] && hard[1] >= hard[2] && hard[0] < 12, "{hard:?}");
        assert!((4..30).contains(&work(Material::Moonwood, iron, clean).unwrap()));
        assert!(work(Material::Moonwood, iron, late).is_none() && work(Material::Moonwood, star, late).is_some());
        assert_eq!(work(Material::Wood, star, clean), Some(1));
    }
}
