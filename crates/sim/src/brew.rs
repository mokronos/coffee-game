//! Pulling a shot: grind the right dose, tamp it evenly, stop the flow while it is golden.

pub const DOSE: f32 = 18.0;
pub const MAX_DOSE: f32 = 25.0;
const GRIND_RATE: f32 = 7.0;
pub const SHOT_START: f32 = 1.2;
pub const SHOT_IDEAL: f32 = 5.4;
pub const SHOT_MAX: f32 = 8.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Grind,
    Tamp,
    Pull,
    Done,
}

pub struct Shot {
    pub step: Step,
    pub dose: f32,
    /// Swings between -1 and 1; 0 is a level tamp.
    pub tilt: f32,
    pub pulled: f32,
    /// A finer grinder slows down close to the dose.
    pub precise: bool,
    time: f32,
}

impl Shot {
    pub fn new(precise: bool) -> Self {
        Self { step: Step::Grind, dose: 0.0, tilt: -1.0, pulled: 0.0, precise, time: 0.0 }
    }

    /// `held` is the button being down, `released` and `pressed` are its edges.
    pub fn advance(&mut self, dt: f32, held: bool, pressed: bool, released: bool) {
        match self.step {
            Step::Grind => {
                if held {
                    let slow = if self.precise && self.dose > DOSE - 3.0 { 0.45 } else { 1.0 };
                    self.dose = (self.dose + GRIND_RATE * slow * dt).min(MAX_DOSE);
                }
                if released && self.dose > 6.0 {
                    self.step = Step::Tamp;
                    self.time = 0.0;
                }
            }
            Step::Tamp => {
                self.time += dt;
                self.tilt = -(self.time * 2.6).cos();
                if pressed {
                    self.step = Step::Pull;
                }
            }
            Step::Pull => {
                self.pulled += dt;
                if (pressed && self.pulled > SHOT_START) || self.pulled >= SHOT_MAX {
                    self.step = Step::Done;
                }
            }
            Step::Done => {}
        }
    }

    pub fn dose_score(&self) -> f32 {
        (1.15 - (self.dose - DOSE).abs() / 5.0).clamp(0.0, 1.0)
    }

    pub fn tamp_score(&self) -> f32 {
        (1.15 - self.tilt.abs()).clamp(0.0, 1.0)
    }

    pub fn pull_score(&self) -> f32 {
        (1.12 - (self.pulled - SHOT_IDEAL).abs() / 3.0).clamp(0.0, 1.0)
    }

    pub fn score(&self) -> f32 {
        0.3 * self.dose_score() + 0.25 * self.tamp_score() + 0.45 * self.pull_score()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pull(dose: f32, stop: f32) -> f32 {
        let mut shot = Shot::new(false);
        let dt = 1.0 / 60.0;
        while shot.dose < dose {
            shot.advance(dt, true, false, false);
        }
        shot.advance(dt, false, false, true);
        while shot.tilt < 0.0 {
            shot.advance(dt, false, false, false);
        }
        shot.advance(dt, false, true, false);
        while shot.pulled < stop {
            shot.advance(dt, false, false, false);
        }
        shot.advance(dt, false, true, false);
        assert_eq!(shot.step, Step::Done);
        shot.score()
    }

    #[test]
    fn a_careful_shot_beats_a_rushed_one() {
        assert!(pull(DOSE, SHOT_IDEAL) > 0.97);
        assert!(pull(10.0, 2.0) < 0.5);
    }
}
