//! Picking: cherries on a branch ripen while you watch. Take the red ones.

use crate::rng::Rng;

pub const CHERRIES: usize = 10;
pub const SECONDS: f32 = 13.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Green,
    Ripe,
    Overripe,
}

#[derive(Clone, Copy, Debug)]
pub struct Cherry {
    pub ripeness: f32,
    speed: f32,
    pub picked: Option<Grade>,
}

impl Cherry {
    pub fn grade(&self) -> Grade {
        match self.ripeness {
            r if r < 0.7 => Grade::Green,
            r if r < 1.25 => Grade::Ripe,
            _ => Grade::Overripe,
        }
    }
}

pub struct Branch {
    pub cherries: [Cherry; CHERRIES],
    pub time: f32,
}

impl Branch {
    pub fn new(rng: &mut Rng) -> Self {
        let cherries = std::array::from_fn(|i| Cherry {
            ripeness: 0.75 - 0.11 * i as f32 + rng.range(-0.1, 0.1),
            speed: rng.range(0.1, 0.15),
            picked: None,
        });
        Self { cherries, time: 0.0 }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        for cherry in self.cherries.iter_mut().filter(|c| c.picked.is_none()) {
            cherry.ripeness += cherry.speed * dt;
        }
    }

    pub fn pick(&mut self, i: usize) -> Option<Grade> {
        let cherry = &mut self.cherries[i];
        if cherry.picked.is_some() {
            return None;
        }
        cherry.picked = Some(cherry.grade());
        cherry.picked
    }

    pub fn is_done(&self) -> bool {
        self.time >= SECONDS || self.cherries.iter().all(|c| c.picked.is_some())
    }

    /// How many cherries are in the basket and how good they are.
    pub fn harvest(&self) -> (u32, f32) {
        let picked: Vec<Grade> = self.cherries.iter().filter_map(|c| c.picked).collect();
        if picked.is_empty() {
            return (0, 0.0);
        }
        let worth: f32 = picked
            .iter()
            .map(|grade| match grade {
                Grade::Ripe => 1.0,
                Grade::Overripe => 0.45,
                Grade::Green => 0.2,
            })
            .sum();
        (picked.len() as u32, worth / picked.len() as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patient_picker_can_get_every_cherry_ripe() {
        for seed in 1..40 {
            let mut branch = Branch::new(&mut Rng::new(seed * 7919));
            while !branch.is_done() {
                branch.step(1.0 / 60.0);
                if let Some(i) = (0..CHERRIES).find(|&i| branch.cherries[i].picked.is_none() && branch.cherries[i].grade() == Grade::Ripe) {
                    branch.pick(i);
                }
            }
            let (amount, quality) = branch.harvest();
            assert!(amount >= 8 && quality == 1.0, "seed {seed}: {amount} at {quality}");
        }
    }
}
