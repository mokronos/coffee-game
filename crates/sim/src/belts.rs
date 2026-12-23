//! Belts between the machines. They run where the player walked while the belt was rolled out.

use serde::{Deserialize, Serialize};

use crate::beans::Beans;

/// Map pixels a crate travels in a game hour.
const PACE: f32 = 1300.0;
/// Map pixels that one wood and one copper are enough for.
const PER_PIECE: f32 = 110.0;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Line {
    FieldToMill,
    MillToPatio,
    PatioToRoaster,
}

impl Line {
    pub const ALL: [Self; 3] = [Self::FieldToMill, Self::MillToPatio, Self::PatioToRoaster];

    pub fn name(self) -> &'static str {
        match self {
            Self::FieldToMill => "Cherry belt",
            Self::MillToPatio => "Washed bean belt",
            Self::PatioToRoaster => "Green bean belt",
        }
    }

    pub fn towards(self) -> &'static str {
        match self {
            Self::FieldToMill => "the water mill",
            Self::MillToPatio => "the drying beds",
            Self::PatioToRoaster => "the roaster",
        }
    }
}

/// A crate under way.
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Crate {
    pub beans: Beans,
    pub gone: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Belt {
    pub line: Line,
    /// Corners from start to end, in map pixels.
    pub path: Vec<(f32, f32)>,
    pub running: bool,
    pub crates: Vec<Crate>,
}

pub fn length(path: &[(f32, f32)]) -> f32 {
    path.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}

/// Pieces of wood, and of copper, for a belt of this length.
pub fn cost(length: f32) -> u32 {
    (length / PER_PIECE).ceil().max(1.0) as u32
}

impl Belt {
    pub fn new(line: Line, path: Vec<(f32, f32)>) -> Self {
        Self { line, path, running: true, crates: Vec::new() }
    }

    pub fn length(&self) -> f32 {
        length(&self.path)
    }

    /// The place this far along the belt, and which way it runs there.
    pub fn at(&self, gone: f32) -> ((f32, f32), (f32, f32)) {
        let mut left = gone;
        let mut last = (self.path[0], (1.0, 0.0));
        for w in self.path.windows(2) {
            let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let long = dx.hypot(dy).max(0.01);
            let way = (dx / long, dy / long);
            if left <= long {
                return ((w[0].0 + way.0 * left, w[0].1 + way.1 * left), way);
            }
            left -= long;
            last = (w[1], way);
        }
        last
    }

    pub fn load(&mut self, beans: Beans) {
        self.crates.push(Crate { beans, gone: 0.0 });
    }

    pub fn has_room(&self) -> bool {
        self.crates.last().is_none_or(|c| c.gone > 40.0)
    }

    /// Moves the crates. Returns the ones that arrive and that the other end has room for.
    pub fn pass(&mut self, hours: f32, mut room: usize) -> Vec<Beans> {
        if !self.running {
            return Vec::new();
        }
        let end = self.length();
        let mut ahead = f32::MAX;
        let mut out = Vec::new();
        self.crates.retain_mut(|c| {
            c.gone = (c.gone + PACE * hours).min(end).min(ahead - 18.0).max(0.0);
            if c.gone >= end && room > 0 {
                room -= 1;
                out.push(c.beans);
                return false;
            }
            ahead = c.gone;
            true
        });
        out
    }
}

/// Straightens recorded footsteps, so that the belt has few corners.
pub fn tidy(steps: &[(f32, f32)]) -> Vec<(f32, f32)> {
    const SLACK: f32 = 5.0;
    if steps.len() < 3 {
        return steps.to_vec();
    }
    let (a, b) = (steps[0], steps[steps.len() - 1]);
    let long = (b.0 - a.0).hypot(b.1 - a.1);
    let off = |p: (f32, f32)| {
        if long < 0.01 { (p.0 - a.0).hypot(p.1 - a.1) } else { ((b.0 - a.0) * (a.1 - p.1) - (a.0 - p.0) * (b.1 - a.1)).abs() / long }
    };
    let (i, most) = (1..steps.len() - 1).map(|i| (i, off(steps[i]))).max_by(|a, b| a.1.total_cmp(&b.1)).expect("there is a middle");
    if most < SLACK {
        return vec![a, b];
    }
    let mut path = tidy(&steps[..=i]);
    path.pop();
    path.extend(tidy(&steps[i..]));
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beans::{Form, Variety};

    #[test]
    fn footsteps_become_a_belt_that_carries_crates_to_its_end() {
        let steps: Vec<_> = (0..40).map(|i| (i as f32 * 5.0, (i % 2) as f32)).chain((0..20).map(|i| (200.0, i as f32 * 5.0))).collect();
        let mut belt = Belt::new(Line::MillToPatio, tidy(&steps));
        assert!(belt.path.len() < 6, "{:?}", belt.path);
        let beans = Beans { variety: Variety::Valley, form: Form::Washed, quality: 0.8, amount: 12 };
        belt.load(beans);
        assert!(!belt.has_room() && belt.pass(0.05, 1).is_empty() && belt.has_room());
        assert!(belt.pass(1.0, 0).is_empty(), "it waits while there is no room");
        assert_eq!(belt.pass(0.01, 1), [beans]);
        let ((x, y), _) = belt.at(1e6);
        assert_eq!((x, y), (200.0, 95.0));
    }
}
