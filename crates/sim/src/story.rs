//! How you got here, what Alma left behind, and what happens when her list is done.

use coffee_text::{self as text, tr};
use serde::{Deserialize, Serialize};

pub fn intro() -> [&'static str; 6] {
    [tr!("intro-1"), tr!("intro-2"), tr!("intro-3"), tr!("intro-4"), tr!("intro-5"), tr!("intro-6")]
}

pub fn festival() -> [&'static str; 6] {
    [tr!("festival-1"), tr!("festival-2"), tr!("festival-3"), tr!("festival-4"), tr!("festival-5"), tr!("festival-6")]
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wish {
    Cups,
    Coffees,
    Star,
    Shelf,
    Place,
    Friends,
}

impl Wish {
    pub const ALL: [Self; 6] = [Self::Cups, Self::Coffees, Self::Star, Self::Shelf, Self::Place, Self::Friends];

    pub fn name(self) -> &'static str {
        text::name("wish", self)
    }


    pub fn about(self) -> &'static str {
        text::said("wish", self, "about")
    }


    pub fn goal(self) -> u32 {
        match self {
            Self::Cups => 60,
            Self::Coffees => 3,
            Self::Star => 1,
            Self::Shelf | Self::Friends => 6,
            Self::Place => 70,
        }
    }

    /// What Alma wrote next to it.
    pub fn granted(self) -> &'static str {
        text::said("wish", self, "granted")
    }

}
