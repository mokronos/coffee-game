//! The most useful thing to do now, for players who are not sure.

use coffee_text::tr;
use crate::{
    beans::Form,
    farm::{Bed, Plot},
    game::{Game, Upgrade},
    gear::{Metal, Part},
    material::Material,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Plot(usize),
    Mill,
    Bed(usize),
    Roaster,
    Machine,
    Sign,
    Market,
    Forest(usize),
    Home,
    Board,
    Wheel,
    Kiln,
    Workbench,
    Forge,
    Stones,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub text: &'static str,
    pub place: Option<Place>,
}

impl Game {
    pub fn next_step(&self) -> Step {
        let step = |text, place| Step { text, place: Some(place) };
        let count = |form: Form| self.pantry.count(|f| f == form);
        let roasted = self.pantry.count(|f| matches!(f, Form::Roasted(_)));
        let plot = |wanted: fn(&Plot) -> bool| self.plots.iter().position(wanted).map(Place::Plot);
        let bed = |wanted: fn(&Bed) -> bool| self.beds.iter().position(wanted).map(Place::Bed);
        if self.cup.is_some() {
            return Step { text: tr!("guide-cup"), place: None };
        }
        if self.can_light_lanterns() {
            return if self.hour >= 18.0 {
                step(tr!("guide-lanterns-now"), Place::Stones)
            } else {
                step(tr!("guide-lanterns-later"), Place::Stones)
            };
        }
        if self.hour >= 20.0 {
            return step(tr!("guide-bed"), Place::Home);
        }
        if !self.open && roasted > 0 && self.hour < 17.5 {
            return step(tr!("guide-open"), Place::Sign);
        }
        if let Some(place) = bed(Bed::is_dry) {
            return step(tr!("guide-dry"), place);
        }
        if !self.has(Upgrade::AutoRake)
            && let Some(place) = bed(Bed::wants_turning)
        {
            return step(tr!("guide-turn"), place);
        }
        if let Some(place) = plot(Plot::is_ripe) {
            return step(tr!("guide-ripe"), place);
        }
        if let Some(place) = plot(Plot::is_thirsty) {
            return step(tr!("guide-thirsty"), place);
        }
        if count(Form::Cherry) > 0 {
            return step(tr!("guide-cherries"), Place::Mill);
        }
        if count(Form::Washed) > 0
            && let Some(place) = bed(|b| b.beans.is_none())
        {
            return step(tr!("guide-washed"), place);
        }
        if count(Form::Green) > 0 {
            return step(tr!("guide-green"), Place::Roaster);
        }
        if self.kiln.is_finished() {
            return step(tr!("guide-kiln-done"), Place::Kiln);
        }
        if let Some(i) = plot(|p| p.bush.is_none()).filter(|_| self.seeds.values().any(|&n| n > 0)) {
            return step(tr!("guide-plant"), i);
        }
        if (0..self.board.len()).any(|i| self.can_fulfil(i)) {
            return step(tr!("guide-board"), Place::Board);
        }
        if self.open && roasted > 0 && self.hour < self.last_order() {
            return Step { text: tr!("guide-serve"), place: None };
        }
        if let Some(bush) = self.wild.iter().position(|&days| days == 0) {
            return step(tr!("guide-wild"), Place::Forest(bush));
        }
        if !self.kiln.pots.is_empty() && self.kiln.hours_left.is_none() && self.has_wood_for_kiln() {
            return step(tr!("guide-kiln"), Place::Kiln);
        }
        if self.materials(Material::Clay) >= 2 && self.kiln.has_room(self.kiln_room()) {
            return step(tr!("guide-clay"), Place::Wheel);
        }
        if self.gear(Part::Axe).is_none() && self.fuel(Part::Axe, Metal::Copper).is_some() {
            return step(tr!("guide-axe"), Place::Forge);
        }
        if self.materials(Material::Wood) >= 4 {
            return step(tr!("guide-wood"), Place::Workbench);
        }
        if self.coins >= 60 {
            return step(tr!("guide-coins"), Place::Market);
        }
        Step { text: tr!("guide-rest"), place: None }
    }
}
