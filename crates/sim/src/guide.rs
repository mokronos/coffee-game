//! The most useful thing to do now, for players who are not sure.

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
            return Step { text: "Bring the cup to your guest.", place: None };
        }
        if self.can_light_lanterns() {
            return if self.hour >= 18.0 {
                step("All six stones glow. Go up to the stone circle in the forest.", Place::Stones)
            } else {
                step("Alma's list is done. Come to the stone circle when it gets dark.", Place::Stones)
            };
        }
        if self.hour >= 20.0 {
            return step("It's getting late. Go to bed in your cottage to start a new day.", Place::Home);
        }
        if !self.open && roasted > 0 && self.hour < 17.5 {
            return step("You have roasted beans. Turn the sign at the terrace to open the cafe.", Place::Sign);
        }
        if let Some(place) = bed(Bed::is_dry) {
            return step("The beans on the patio are dry. Collect them.", place);
        }
        if !self.has(Upgrade::AutoRake)
            && let Some(place) = bed(Bed::wants_turning)
        {
            return step("The drying beans want to be turned, or they spoil.", place);
        }
        if let Some(place) = plot(Plot::is_ripe) {
            return step("There are ripe coffee cherries in the field. Pick them.", place);
        }
        if let Some(place) = plot(Plot::is_thirsty) {
            return step("Water the bushes. They only grow overnight if they are wet.", place);
        }
        if count(Form::Cherry) > 0 {
            return step("There are coffee beans inside your cherries. Wash them out at the water mill.", Place::Mill);
        }
        if count(Form::Washed) > 0
            && let Some(place) = bed(|b| b.beans.is_none())
        {
            return step("Your washed beans have to dry. Spread them on a drying bed at the patio.", place);
        }
        if count(Form::Green) > 0 {
            return step("Your green beans are ready for the fire. Roast them at the brick yard.", Place::Roaster);
        }
        if self.kiln.is_finished() {
            return step("The kiln has cooled down. See what became of your cups.", Place::Kiln);
        }
        if let Some(i) = plot(|p| p.bush.is_none()).filter(|_| self.seeds.values().any(|&n| n > 0)) {
            return step("You have seeds and a free plot. Plant them.", i);
        }
        if (0..self.board.len()).any(|i| self.can_fulfil(i)) {
            return step("You have what somebody on the notice board is looking for.", Place::Board);
        }
        if self.open && roasted > 0 && self.hour < self.last_order() {
            return Step { text: "Take orders at the counter, then make the coffee at the machine.", place: None };
        }
        if let Some(bush) = self.wild.iter().position(|&days| days == 0) {
            return step("Wild coffee is ripe in the cloud forest, up the stairs.", Place::Forest(bush));
        }
        if !self.kiln.pots.is_empty() && self.kiln.hours_left.is_none() && self.has_wood_for_kiln() {
            return step("Your clay cups are waiting in the kiln. Light it.", Place::Kiln);
        }
        if self.materials(Material::Clay) >= 2 && self.kiln.has_room(self.kiln_room()) {
            return step("You have clay. Shape a cup on the potter's wheel.", Place::Wheel);
        }
        if self.gear(Part::Axe).is_none() && self.fuel(Part::Axe, Metal::Copper).is_some() {
            return step("You have copper and wood. Light the forge and make yourself a better axe.", Place::Forge);
        }
        if self.materials(Material::Wood) >= 4 {
            return step("You have wood. Build something nice at the carpenter's bench.", Place::Workbench);
        }
        if self.coins >= 60 {
            return step("You have saved some coins. See what the market has.", Place::Market);
        }
        Step { text: "Take a walk and gather what you find, or rest on a bench until something is ready.", place: None }
    }
}
