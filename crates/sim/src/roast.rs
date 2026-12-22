//! Roasting: the flame heats the drum with a delay, heat develops the beans, and you choose when to stop.

use crate::beans::RoastLevel;

pub const SCORCH_TEMP: f32 = 232.0;
pub const FIRST_CRACK: f32 = 0.34;
pub const SECOND_CRACK: f32 = 0.8;
const ZONE: f32 = 0.055;

pub struct Roast {
    pub flame: f32,
    pub temp: f32,
    pub development: f32,
    pub scorch: f32,
    pub time: f32,
}

impl Default for Roast {
    fn default() -> Self {
        Self { flame: 0.0, temp: 95.0, development: 0.0, scorch: 0.0, time: 0.0 }
    }
}

pub fn target(level: RoastLevel) -> f32 {
    match level {
        RoastLevel::Light => 0.46,
        RoastLevel::Medium => 0.68,
        RoastLevel::Dark => 0.9,
    }
}

impl Roast {
    pub fn step(&mut self, dt: f32, heat: bool) {
        self.time += dt;
        let wanted = if heat { 1.0 } else { 0.0 };
        self.flame += (wanted - self.flame) * 2.5 * dt;
        self.temp += (110.0 + 210.0 * self.flame - self.temp) * 0.16 * dt;
        let warmth = ((self.temp - 140.0) / 70.0).max(0.0);
        self.development = (self.development + warmth.powf(1.4) * 0.065 * dt).min(1.3);
        if self.temp > SCORCH_TEMP {
            self.scorch = (self.scorch + 0.12 * dt).min(0.6);
        }
    }

    pub fn is_cracking(&self) -> bool {
        (FIRST_CRACK..FIRST_CRACK + 0.12).contains(&self.development) || self.development > SECOND_CRACK
    }

    pub fn can_stop(&self) -> bool {
        self.development > 0.3
    }

    pub fn level(&self) -> RoastLevel {
        match self.development {
            d if d < 0.57 => RoastLevel::Light,
            d if d < 0.79 => RoastLevel::Medium,
            _ => RoastLevel::Dark,
        }
    }

    /// 1 for a clean stop in the middle of a roast level.
    pub fn score(&self) -> f32 {
        let miss = ((self.development - target(self.level())).abs() - ZONE * 0.5).max(0.0);
        (1.0 - miss * 4.0 - self.scorch).clamp(0.1, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_is_reachable_with_a_clean_score() {
        for level in RoastLevel::ALL {
            let mut roast = Roast::default();
            while roast.development < target(level) {
                let heat = roast.temp < 212.0;
                roast.step(1.0 / 60.0, heat);
            }
            assert_eq!(roast.level(), level);
            assert!(roast.score() > 0.95, "{level:?}: {}", roast.score());
            assert!((8.0..32.0).contains(&roast.time), "{level:?} takes {} s", roast.time);
        }
    }

    #[test]
    fn full_blast_scorches() {
        let mut roast = Roast::default();
        while roast.development < target(RoastLevel::Dark) {
            roast.step(1.0 / 60.0, true);
        }
        assert!(roast.score() < 0.85);
    }
}
