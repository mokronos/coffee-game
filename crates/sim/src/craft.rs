//! Hammering furniture together: hit each nail when the hammer is straight above it.

pub const NAILS: usize = 5;

#[derive(Default)]
pub struct Hammering {
    pub hits: Vec<f32>,
    time: f32,
}

impl Hammering {
    pub fn step(&mut self, dt: f32) {
        self.time += dt * (2.1 + 0.55 * self.hits.len() as f32);
    }

    /// From -1 to 1. 0 is right on the nail.
    pub fn aim(&self) -> f32 {
        -self.time.cos()
    }

    pub fn hit(&mut self) -> f32 {
        let score = (1.12 - self.aim().abs() * 1.25).clamp(0.05, 1.0);
        self.hits.push(score);
        self.time = 0.0;
        score
    }

    pub fn is_done(&self) -> bool {
        self.hits.len() >= NAILS
    }

    pub fn score(&self) -> f32 {
        self.hits.iter().sum::<f32>() / self.hits.len().max(1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_matters() {
        let build = |wait: fn(&Hammering) -> bool| {
            let mut work = Hammering::default();
            while !work.is_done() {
                work.step(1.0 / 60.0);
                if wait(&work) {
                    work.hit();
                }
            }
            work.score()
        };
        assert!(build(|w| w.aim().abs() < 0.08) > 0.95);
        assert!(build(|_| true) < 0.2);
    }
}
