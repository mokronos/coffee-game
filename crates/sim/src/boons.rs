//! Small things that do somebody good for a few hours: an apple, cold water, a wish.

use coffee_text::tr;
use serde::{Deserialize, Serialize};

use crate::{game::Game, skills::Stat};

const HOURS: f32 = 4.0;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Boon {
    Apple,
    Water,
    Honey,
    Chime,
    Wish,
    Dance,
    Paint,
    /// These come from friends.
    Hug,
    Five,
    Cheers,
    Team,
}

impl Boon {
    fn gives(self) -> (Stat, f32) {
        match self {
            Self::Apple => (Stat::Walk, 0.15),
            Self::Water => (Stat::Strength, 0.25),
            Self::Honey => (Stat::Tips, 0.2),
            Self::Chime => (Stat::Wisdom, 0.2),
            Self::Wish => (Stat::Finds, 0.4),
            Self::Dance => (Stat::Gather, 0.35),
            Self::Paint => (Stat::Friends, 0.3),
            Self::Hug => (Stat::Friends, 0.2),
            Self::Five => (Stat::Gather, 0.2),
            Self::Cheers => (Stat::Tips, 0.15),
            Self::Team => (Stat::Strength, 0.35),
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Apple => "apple",
            Self::Water => "drop",
            Self::Honey => "honey",
            Self::Chime => "bell",
            Self::Wish => "wish",
            Self::Dance => "glowcap",
            Self::Paint => "brush",
            Self::Hug => "heart",
            Self::Five => "hand",
            Self::Cheers => "espresso",
            Self::Team => "wood",
        }
    }

    pub fn about(self) -> String {
        let (stat, share) = self.gives();
        tr!("gain", share = (share * 100.0).round(), what = stat.about())
    }
}

impl Game {
    /// Lasts from now on, however much of it was left.
    pub fn enjoy(&mut self, boon: Boon) {
        self.boons.retain(|(b, _)| *b != boon);
        self.boons.push((boon, HOURS));
    }

    pub(crate) fn wear_off(&mut self, hours: f32) {
        self.boons.iter_mut().for_each(|(_, left)| *left -= hours);
        self.boons.retain(|(_, left)| *left > 0.0);
    }

    /// What does somebody good right now, and for how many more hours.
    pub fn boons(&self) -> &[(Boon, f32)] {
        &self.boons
    }

    pub(crate) fn boost(&self, stat: Stat) -> f32 {
        self.boons.iter().map(|(boon, _)| boon.gives()).filter(|(s, _)| *s == stat).map(|(_, share)| share).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pastimes::Thing;

    #[test]
    fn an_apple_helps_until_it_has_worn_off() {
        let mut game = Game::new(4);
        let before = game.stat(Stat::Walk);
        game.touch(1, Thing::FruitTree);
        assert!(game.stat(Stat::Walk) > before + 0.1);
        game.pass(HOURS - 0.5);
        assert!(game.stat(Stat::Walk) > before);
        game.pass(1.0);
        assert_eq!(game.stat(Stat::Walk), before);
    }
}
