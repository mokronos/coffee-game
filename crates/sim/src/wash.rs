//! Washing: hold the sluice open to keep the wheel turning at the speed the pulper likes.

pub const BAND: f32 = 0.14;
const RUN_SECONDS: f32 = 6.0;

#[derive(Default)]
pub struct Mill {
    pub speed: f32,
    pub progress: f32,
    pub time: f32,
    pub damage: f32,
}

impl Mill {
    /// Middle of the good speed range. The river does not hold still.
    pub fn target(&self) -> f32 {
        0.55 + 0.17 * (self.time * 0.8).sin()
    }

    pub fn is_happy(&self) -> bool {
        (self.speed - self.target()).abs() < BAND
    }

    pub fn step(&mut self, dt: f32, open: bool) {
        self.time += dt;
        let pull = if open { 1.1 } else { 0.0 };
        self.speed += (pull - self.speed) * 0.9 * dt;
        if self.is_happy() {
            self.progress = (self.progress + dt / RUN_SECONDS).min(1.0);
        } else if self.speed > self.target() {
            self.damage = (self.damage + 0.12 * dt).min(0.6);
            self.progress = (self.progress + 0.5 * dt / RUN_SECONDS).min(1.0);
        }
    }

    pub fn is_done(&self) -> bool {
        self.progress >= 1.0
    }

    pub fn care(&self) -> f32 {
        1.0 - self.damage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(open: impl Fn(&Mill) -> bool) -> Mill {
        let mut mill = Mill::default();
        while !mill.is_done() && mill.time < 60.0 {
            let open = open(&mill);
            mill.step(1.0 / 60.0, open);
        }
        mill
    }

    #[test]
    fn steady_hands_beat_an_open_gate() {
        let steady = run(|m| m.speed < m.target());
        let careless = run(|_| true);
        assert!(steady.time < 11.0 && steady.care() > 0.98);
        assert!(careless.is_done() && careless.care() < 0.7);
    }
}
