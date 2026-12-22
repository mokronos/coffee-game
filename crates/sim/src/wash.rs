//! Washing: hold the sluice open to keep the wheel turning at the speed the pulper likes.
//! Too slow leaves fruit on the beans, too fast breaks them. Every second counts towards the result.

pub const BAND: f32 = 0.12;
const RUN_SECONDS: f32 = 12.0;
/// This far outside the good range a second is worth nothing.
const LOST: f32 = 0.34;

#[derive(Default)]
pub struct Mill {
    pub speed: f32,
    /// Shares of the batch.
    pub sticky: f32,
    pub broken: f32,
    pub washed: f32,
    pub time: f32,
}

impl Mill {
    /// Middle of the good speed range. The river does not hold still.
    pub fn target(&self) -> f32 {
        0.55 + 0.17 * (self.time * 0.8).sin() + 0.07 * (self.time * 2.3).sin()
    }

    pub fn is_happy(&self) -> bool {
        (self.speed - self.target()).abs() < BAND
    }

    /// Cherries only start to fall once the wheel has got going.
    pub fn is_running(&self) -> bool {
        self.time > 1.1
    }

    pub fn step(&mut self, dt: f32, open: bool) {
        self.time += dt;
        let pull = if open { 1.1 } else { 0.0 };
        self.speed += (pull - self.speed) * 0.9 * dt;
        if !self.is_running() || self.is_done() {
            return;
        }
        let share = dt / RUN_SECONDS;
        let off = self.speed - self.target();
        let lost = share * ((off.abs() - BAND) / LOST).clamp(0.0, 1.0);
        self.washed += share;
        *if off < 0.0 { &mut self.sticky } else { &mut self.broken } += lost;
    }

    pub fn is_done(&self) -> bool {
        self.washed >= 1.0
    }

    /// Quality of what has been washed so far.
    pub fn care(&self) -> f32 {
        if self.washed == 0.0 { 1.0 } else { (1.0 - 1.1 * (self.sticky + self.broken) / self.washed).clamp(0.1, 1.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(open: impl Fn(&Mill) -> bool) -> Mill {
        let mut mill = Mill::default();
        while !mill.is_done() {
            let open = open(&mill);
            mill.step(1.0 / 60.0, open);
        }
        mill
    }

    #[test]
    fn both_too_slow_and_too_fast_cost_quality() {
        let steady = run(|m| m.speed < m.target());
        let flooded = run(|_| true);
        let trickle = run(|m| m.speed < 0.25);
        assert!(steady.care() > 0.95, "{}", steady.care());
        assert!(flooded.care() < 0.5 && flooded.broken > flooded.sticky, "{}", flooded.care());
        assert!(trickle.care() < 0.6 && trickle.sticky > trickle.broken, "{}", trickle.care());
    }

    #[test]
    fn a_half_hearted_job_lands_in_the_middle() {
        let sloppy = run(|m| (m.time * 0.7) as i32 % 2 == 0);
        assert!((0.35..0.9).contains(&sloppy.care()), "{}", sloppy.care());
    }
}
