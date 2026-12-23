//! When it rains. Every day has its own weather, which only depends on the day.

use crate::{game::Game, rng::Rng};

/// It always starts and stops slowly.
const RAMP: f32 = 0.5;
/// The first days are dry.
const DRY_DAYS: u32 = 2;

/// How hard it rains, from 0 to 1.
pub fn rain(day: u32, hour: f32) -> f32 {
    let mut dice = Rng::new((day as u64 + 11).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    dice.unit();
    if day <= DRY_DAYS || dice.unit() > 0.34 {
        return 0.0;
    }
    let (start, hours, strength) = (dice.range(6.5, 17.0), dice.range(1.5, 5.0), dice.range(0.35, 1.0));
    strength * ((hour - start) / RAMP).min((start + hours - hour) / RAMP).clamp(0.0, 1.0)
}

impl Game {
    pub fn rain(&self) -> f32 {
        rain(self.day, self.hour)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rains_on_some_days_and_never_at_first() {
        let wet = |day| (0..96).filter(|q| rain(day, *q as f32 / 4.0) > 0.2).count();
        assert_eq!(wet(1) + wet(2), 0);
        let days = (3..203).filter(|&d| wet(d) > 0).count();
        assert!((45..95).contains(&days), "{days}");
        assert!((3..203).all(|d| wet(d) < 24));
    }
}
