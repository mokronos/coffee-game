//! Hammering furniture together. A blow beside the head bends the nail, one from the other side sets it straight.

pub const NAILS: usize = 5;
/// Straight blows that drive a nail home.
const BLOWS: f32 = 2.0;

#[derive(Clone, Copy, Default, Debug)]
pub struct Nail {
    /// From 0 to 1, where it sits flush.
    pub depth: f32,
    /// Below 0 it leans left. Beyond 1 it folds.
    pub tilt: f32,
    pub blows: u32,
}

impl Nail {
    pub fn is_folded(&self) -> bool {
        self.tilt.abs() >= 1.0
    }

    pub fn is_done(&self) -> bool {
        self.depth >= 1.0 || self.is_folded()
    }

    fn score(&self) -> f32 {
        if self.is_folded() { 0.1 } else { (1.0 - 0.16 * (self.blows as f32 - BLOWS) - 0.9 * (self.tilt.abs() - 0.1).max(0.0)).clamp(0.1, 1.0) }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blow {
    Home,
    Deeper,
    Bent,
    Straightened,
    Folded,
}

#[derive(Default)]
pub struct Hammering {
    pub nails: [Nail; NAILS],
    pub at: usize,
    time: f32,
}

impl Hammering {
    pub fn step(&mut self, dt: f32) {
        self.time += dt * (2.9 + 0.3 * self.at as f32);
    }

    /// From -1 to 1. 0 is right above the nail.
    pub fn aim(&self) -> f32 {
        -self.time.cos()
    }

    /// Where a blow would leave the nail standing straight.
    pub fn best_aim(&self) -> f32 {
        self.nails[self.at.min(NAILS - 1)].tilt / 1.5
    }

    pub fn hit(&mut self) -> Blow {
        let aim = self.aim();
        let nail = &mut self.nails[self.at];
        let before = nail.tilt.abs();
        nail.blows += 1;
        nail.tilt -= 1.5 * aim;
        if nail.tilt.abs() < 0.12 {
            nail.tilt = 0.0;
        }
        let straight = 1.0 - nail.tilt.abs().max(aim.abs());
        nail.depth += (straight.max(0.0) * 1.25).min(1.0) / BLOWS;
        if nail.depth > 0.92 {
            nail.depth = 1.0;
        }
        let nail = *nail;
        if nail.is_done() {
            self.at += 1;
        }
        // The next swing starts from the other side.
        self.time = (self.time + std::f32::consts::PI) % std::f32::consts::TAU;
        self.time = if self.time < std::f32::consts::PI { 0.0 } else { std::f32::consts::PI };
        match () {
            _ if nail.is_folded() => Blow::Folded,
            _ if nail.depth >= 1.0 => Blow::Home,
            _ if nail.tilt.abs() > before + 0.05 => Blow::Bent,
            _ if before > 0.2 => Blow::Straightened,
            _ => Blow::Deeper,
        }
    }

    pub fn is_done(&self) -> bool {
        self.at >= NAILS
    }

    pub fn score(&self) -> f32 {
        self.nails.iter().map(Nail::score).sum::<f32>() / NAILS as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(ready: fn(&Hammering) -> bool) -> f32 {
        let mut work = Hammering::default();
        while !work.is_done() {
            work.step(1.0 / 60.0);
            if ready(&work) {
                work.hit();
            }
        }
        work.score()
    }

    #[test]
    fn timing_matters() {
        assert!(build(|w| (w.aim() - w.best_aim()).abs() < 0.08) > 0.95);
        assert!(build(|_| true) < 0.2);
    }

    #[test]
    fn a_bent_nail_can_be_straightened_from_the_other_side() {
        let hit_at = |work: &mut Hammering, aim: f32| {
            while (work.aim() - aim).abs() > 0.05 {
                work.step(0.01);
            }
            work.hit()
        };
        let mut work = Hammering::default();
        assert_eq!(hit_at(&mut work, 0.4), Blow::Bent);
        assert!(work.nails[0].tilt < -0.5);
        assert_eq!(hit_at(&mut work, -0.4), Blow::Straightened);
        assert!(work.nails[0].tilt.abs() < 0.15);
        let mut work = Hammering::default();
        hit_at(&mut work, 0.5);
        assert_eq!(hit_at(&mut work, 0.5), Blow::Folded);
    }
}
