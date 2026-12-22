//! How you got here, what Alma left behind, and what happens when her list is done.

use serde::{Deserialize, Serialize};

pub const INTRO: [&str; 6] = [
    "You fell asleep on the last coach of the day. You woke up because it had stopped, and it wasn't going to start again.",
    "The valley is small. A river, a bridge, six neighbours. And above the water, a coffee shop with its lights on and nobody in it.",
    "The key was under the mat, wrapped in a note:\n\"Back soon. Water the bushes. Alma.\"\nThe note is nine years old.",
    "Under the counter lay Alma's notebook. How to turn a red cherry into a cup of coffee, step by step, with drawings.",
    "On the last page there's a list. \"Six things this valley needs before the lanterns will fly again.\" Nothing on it is ticked off.",
    "A cat is asleep on the list. You decide to stay until it wakes up.",
];

pub const FESTIVAL: [&str; 6] = [
    "All six stones are humming. Down in the valley, doors open. One after the other, they come up the stairs.",
    "Tobi brought buns. Pia brought more buns, because of Tobi's buns. Juno arrives on time, and has to sit down for a moment.",
    "Marlo doesn't say anything. Then Marlo rings the old ferry bell, once, and nine years of lanterns go up at the same time.",
    "Somebody next to you smells of salt and far away. \"I wrote 'back soon',\" says Alma. \"I never said how soon.\"",
    "\"You've changed the chairs.\" A long look at the terrace lights below. \"Good. It was time someone changed the chairs.\"",
    "Alma presses the notebook into your hands. On the last page, under six ticks, there's a new line in fresh ink:\n\"7. Keep it open.\"",
];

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
        match self {
            Self::Cups => "A full house",
            Self::Coffees => "All three coffees",
            Self::Star => "A star in the milk",
            Self::Shelf => "Cups with fingerprints",
            Self::Place => "A place worth staying",
            Self::Friends => "Good neighbours",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Cups => "Serve 60 cups of coffee.",
            Self::Coffees => "Serve a really good cup of Valley, of Cloud and of Ember.",
            Self::Star => "Serve a latte with a diamond star.",
            Self::Shelf => "Fill the shelf with six handmade cups.",
            Self::Place => "Decorate the cafe until it has 70 charm.",
            Self::Friends => "Reach three hearts with all six neighbours.",
        }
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
        match self {
            Self::Cups => "\"An empty chair is just furniture,\" wrote Alma. Yours aren't furniture any more.",
            Self::Coffees => "\"One for the morning, one for the fog, one for arguments.\" You can make all three now.",
            Self::Star => "\"It took me four years. Don't tell them it took me four years.\" It didn't take you four years.",
            Self::Shelf => "\"Coffee tastes better from a cup that somebody was nervous about.\" The shelf is full.",
            Self::Place => "\"They come for the coffee and stay for the lamp in the corner.\" You have the lamp, and the corner.",
            Self::Friends => "\"If you know how all of them take it, you live here.\" You know how all of them take it.",
        }
    }
}
