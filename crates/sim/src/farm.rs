use serde::{Deserialize, Serialize};

use crate::beans::{Beans, Form, Variety};

pub const RIPE: u8 = 4;
const REGROW_FROM: u8 = 2;
/// Hours of daylight until washed beans are dry.
const DRY_HOURS: f32 = 5.0;
/// Beans want turning after this many hours and start to spoil an hour later.
const TURN_HOURS: f32 = 1.5;
const SPOIL_AFTER: f32 = TURN_HOURS + 1.0;
const SPOIL_PER_HOUR: f32 = 0.12;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Bush {
    pub variety: Variety,
    pub growth: u8,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Plot {
    pub bush: Option<Bush>,
    pub watered: bool,
    /// Nights for which compost or ash still helps.
    #[serde(default)]
    pub rich: u8,
}

impl Plot {
    pub fn is_ripe(&self) -> bool {
        self.bush.is_some_and(|b| b.growth >= RIPE)
    }

    pub fn is_thirsty(&self) -> bool {
        !self.watered && self.bush.is_some_and(|b| b.growth < RIPE)
    }

    pub fn night(&mut self) {
        if let Some(bush) = &mut self.bush
            && self.watered
        {
            bush.growth = (bush.growth + 1).min(RIPE);
        }
        self.watered = false;
    }

    /// Would grow faster with something to eat.
    pub fn is_hungry(&self) -> bool {
        self.rich == 0 && self.bush.is_some_and(|b| b.growth < RIPE)
    }

    pub fn harvested(&mut self) {
        if let Some(bush) = &mut self.bush {
            bush.growth = REGROW_FROM;
        }
    }
}

/// How fast beans dry, get tired of lying still, and spoil. 1 is usual.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub sun: f32,
    pub stillness: f32,
    pub spoiling: f32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Bed {
    pub beans: Option<Beans>,
    pub dryness: f32,
    pub still_hours: f32,
}

impl Bed {
    pub const CAPACITY: u32 = 12;

    pub fn spread(&mut self, beans: Beans) {
        *self = Self { beans: Some(beans), ..Self::default() };
    }

    pub fn is_dry(&self) -> bool {
        self.beans.is_some() && self.dryness >= 1.0
    }

    pub fn wants_turning(&self) -> bool {
        self.beans.is_some() && !self.is_dry() && self.still_hours >= TURN_HOURS
    }

    pub fn turn(&mut self) {
        self.still_hours = 0.0;
    }

    pub fn dry(&mut self, hours: f32, air: Air) {
        if self.is_dry() {
            return;
        }
        let Some(beans) = &mut self.beans else { return };
        self.dryness += hours / DRY_HOURS * air.sun;
        self.still_hours += hours * air.stillness;
        if self.still_hours > SPOIL_AFTER {
            beans.quality = (beans.quality - SPOIL_PER_HOUR * air.spoiling * hours).max(0.1);
        }
    }

    pub fn collect(&mut self) -> Option<Beans> {
        if !self.is_dry() {
            return None;
        }
        let beans = self.beans.take()?;
        *self = Self::default();
        Some(Beans { form: Form::Green, ..beans })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bushes_only_grow_when_watered_and_bear_fruit_again() {
        let mut plot = Plot { bush: Some(Bush { variety: Variety::Valley, growth: 0 }), watered: false, rich: 0 };
        plot.night();
        assert_eq!(plot.bush.unwrap().growth, 0);
        let days_to_ripe = |plot: &mut Plot| {
            (1..10).find(|_| {
                plot.watered = true;
                plot.night();
                plot.is_ripe()
            })
        };
        let first = days_to_ripe(&mut plot).unwrap();
        plot.harvested();
        assert!(!plot.is_ripe());
        assert!(days_to_ripe(&mut plot).unwrap() < first);
    }

    #[test]
    fn turning_beans_keeps_their_quality() {
        let washed = Beans { variety: Variety::Valley, form: Form::Washed, quality: 0.9, amount: 6 };
        let dry = |turning: bool| {
            let mut bed = Bed::default();
            bed.spread(washed);
            assert!(bed.collect().is_none());
            while !bed.is_dry() {
                bed.dry(0.1, Air { sun: 1.0, stillness: 1.0, spoiling: 1.0 });
                if turning && bed.wants_turning() {
                    bed.turn();
                }
            }
            bed.collect().unwrap()
        };
        assert!(dry(true).quality > 0.88);
        assert!(dry(false).quality < 0.7);
    }
}
