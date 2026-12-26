//! What the sky does. Every day has its own weather, which only depends on the day.

use coffee_text::{self as text};
use serde::{Deserialize, Serialize};

use crate::{game::Game, material::Material, recipes::Drink, rng::Rng};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weather {
    Clear,
    Cloudy,
    Rain,
    Storm,
    Wind,
    Fog,
    Heat,
    /// Rain while the sun shines, and what comes of it.
    Sunshower,
    /// Dandelion seeds everywhere.
    Fluff,
}

/// What a clear night may bring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Night {
    Dark,
    Meteors,
    Lights,
}

/// Everything about the sky at one moment, from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sky {
    pub rain: f32,
    /// How wet the ground is. It lasts longer than the rain.
    pub wet: f32,
    pub cloud: f32,
    pub wind: f32,
    pub fog: f32,
    pub heat: f32,
    pub thunder: f32,
    pub fluff: f32,
    pub rainbow: f32,
    pub meteors: f32,
    pub lights: f32,
}

/// The first days are fine.
const FAIR_DAYS: u32 = 2;
/// Each of these comes once before the cards are shuffled again, so nobody waits long for anything.
const DAYS: [Weather; 12] = [
    Weather::Clear, Weather::Clear, Weather::Clear, Weather::Cloudy, Weather::Rain, Weather::Rain, Weather::Storm, Weather::Wind, Weather::Fog, Weather::Heat, Weather::Sunshower,
    Weather::Fluff,
];
const NIGHTS: [Night; 8] = [Night::Dark, Night::Dark, Night::Dark, Night::Dark, Night::Meteors, Night::Meteors, Night::Lights, Night::Lights];
/// Hours until the ground is dry again.
const DRIES: f32 = 2.2;
/// From here on something counts as seen.
const SEEN: f32 = 0.5;

impl Weather {
    pub const ALL: [Self; 9] = [Self::Clear, Self::Cloudy, Self::Rain, Self::Storm, Self::Wind, Self::Fog, Self::Heat, Self::Sunshower, Self::Fluff];

    pub fn on(day: u32) -> Self {
        if day <= FAIR_DAYS { Self::Clear } else { draw(&DAYS, day - FAIR_DAYS - 1, 0x51) }
    }

    pub fn name(self) -> &'static str {
        text::name("weather", self)
    }


    /// Under which name the first time is remembered.
    pub fn memory(self) -> String {
        format!("{self:?}")
    }

    pub fn about(self) -> &'static str {
        text::said("weather", self, "about")
    }


    /// How the almanac speaks of it before it was there.
    pub fn riddle(self) -> &'static str {
        text::said("weather", self, "riddle")
    }


    /// What can be told on the evening before.
    pub fn omen(self) -> &'static str {
        text::said("weather", self, "omen")
    }


    /// How much of it can be seen right now.
    fn strength(self, sky: &Sky) -> f32 {
        match self {
            Self::Clear => 1.0,
            Self::Cloudy => sky.cloud,
            Self::Rain | Self::Sunshower => 1.8 * sky.rain,
            Self::Storm => sky.thunder,
            Self::Wind => sky.wind,
            Self::Fog => sky.fog,
            Self::Heat => sky.heat,
            Self::Fluff => sky.fluff,
        }
    }

    /// What guests say about it.
    fn small_talk(self) -> Vec<&'static str> {
        if self == Self::Clear { Vec::new() } else { text::lines("weather", self, "small-talk") }
    }


    /// Whether this turns up everywhere on such a day.
    fn brings(self, material: Material) -> bool {
        matches!((self, material), (Self::Wind | Self::Storm, Material::Wood) | (Self::Fog, Material::Glowcap) | (Self::Fluff, Material::Flower))
    }
}

impl Night {
    pub fn on(day: u32) -> Self {
        if day <= FAIR_DAYS { Self::Dark } else { draw(&NIGHTS, day - FAIR_DAYS - 1, 0x97) }
    }
}

/// Draws a card for this day from a deck that is shuffled whenever it runs out.
fn draw<T: Copy>(cards: &[T], day: u32, salt: u64) -> T {
    let mut deck = cards.to_vec();
    let mut dice = dice(day / cards.len() as u32, salt);
    for i in (1..deck.len()).rev() {
        deck.swap(i, dice.index(i + 1));
    }
    deck[day as usize % cards.len()]
}

fn dice(seed: u32, salt: u64) -> Rng {
    let mut dice = Rng::new((seed as u64 + 11).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ salt.wrapping_mul(0xd1b5_4a32_d192_ed03));
    (0..4).for_each(|_| _ = dice.unit());
    dice
}

/// Rises within so many hours after the start and falls again before the end.
fn swell(hour: f32, from: f32, to: f32, ramp: f32) -> f32 {
    ((hour - from) / ramp).min((to - hour) / ramp).clamp(0.0, 1.0)
}

pub fn sky(day: u32, hour: f32) -> Sky {
    let mut dice = dice(day, 0x23);
    let shower = |from: f32, hours: f32, strength: f32, ramp: f32| {
        let to = from + hours;
        let wet = if hour < to { ((hour - from) / 0.6).clamp(0.0, 1.0) } else { (1.0 - (hour - to) / DRIES).max(0.0) };
        (strength * swell(hour, from, to, ramp), wet)
    };
    let mut sky = Sky { wind: 0.08, ..Sky::default() };
    match Weather::on(day) {
        Weather::Clear => {}
        Weather::Cloudy => {
            sky.cloud = 0.85 * swell(hour, 5.0, 21.0, 1.5);
            sky.wind = 0.2;
        }
        Weather::Rain => {
            let (from, hours) = (dice.range(6.5, 15.5), dice.range(2.5, 5.0));
            (sky.rain, sky.wet) = shower(from, hours, dice.range(0.55, 0.85), 0.5);
            sky.cloud = 0.9 * swell(hour, from - 1.5, from + hours + 1.2, 1.2);
            sky.wind = 0.2;
        }
        Weather::Storm => {
            let (from, hours) = (dice.range(12.0, 16.5), dice.range(2.2, 3.4));
            (sky.rain, sky.wet) = shower(from, hours, 1.0, 0.35);
            sky.cloud = swell(hour, from - 2.0, from + hours + 1.0, 1.4);
            sky.wind = 0.1 + 0.75 * swell(hour, from - 1.0, from + hours + 0.4, 0.8);
            sky.thunder = swell(hour, from - 0.4, from + hours + 0.2, 0.4);
        }
        Weather::Wind => {
            sky.wind = 0.1 + 0.9 * swell(hour, 6.0, 21.0, 1.5);
            sky.cloud = 0.15;
        }
        Weather::Fog => {
            sky.fog = ((10.8 - hour) / 2.2).clamp(0.0, 1.0).max(0.55 * ((hour - 19.0) / 1.5).clamp(0.0, 1.0));
            sky.cloud = 0.45 * sky.fog;
            sky.wind = 0.0;
        }
        Weather::Heat => sky.heat = swell(hour, 9.0, 19.5, 1.5),
        Weather::Sunshower => {
            let (from, hours) = (dice.range(9.5, 14.5), dice.range(1.3, 2.0));
            (sky.rain, sky.wet) = shower(from, hours, 0.55, 0.3);
            sky.cloud = 0.25 * swell(hour, from - 0.5, from + hours + 0.5, 0.5);
            sky.rainbow = swell(hour, from + 0.6, from + hours + 1.8, 0.4);
        }
        Weather::Fluff => {
            sky.fluff = swell(hour, 7.0, 20.0, 1.5);
            sky.wind = 0.25;
        }
    }
    let night = ((hour - 20.8) / 0.8).clamp(0.0, 1.0) * (1.0 - sky.cloud.max(sky.fog));
    match Night::on(day) {
        Night::Dark => {}
        Night::Meteors => sky.meteors = night,
        Night::Lights => sky.lights = night,
    }
    sky
}

/// The days on which special things were given away, so that they are given only once.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct Omens {
    #[serde(default)]
    meteor: u32,
    /// The number of the stone that fell last.
    #[serde(default)]
    pub(crate) star: u32,
    #[serde(default)]
    rainbow: u32,
}

/// What lies in the jar at the end of a rainbow.
const JAR: u32 = 30;

impl Game {
    pub fn weather(&self) -> Weather {
        Weather::on(self.day)
    }

    pub fn sky(&self) -> Sky {
        sky(self.day, self.hour)
    }

    pub fn rain(&self) -> f32 {
        self.sky().rain
    }

    /// Something about the weather, if there is any to speak of.
    pub fn small_talk(&mut self) -> Option<&'static str> {
        let weather = self.weather();
        let lines = weather.small_talk();
        let speaks = !lines.is_empty() && weather.strength(&self.sky()) > SEEN && self.chance(0.6);
        speaks.then(|| self.rng.choose(&lines))
    }

    /// How much longer than usual it takes until the next guest comes. Rain sends them in, thunder keeps them at home.
    pub fn reluctance(&self) -> f32 {
        let sky = self.sky();
        (1.0 - 0.3 * sky.rain) * (1.0 + 1.6 * sky.thunder)
    }

    /// The menu as strangers read it today: on a hot day cold drinks stand out.
    pub fn cravings(&self) -> Vec<Drink> {
        let menu = self.menu();
        let extra = if self.sky().heat > SEEN { 3 * menu.len() } else { 0 };
        let iced: Vec<Drink> = menu.iter().copied().filter(|d| d.is_iced()).collect();
        let cold = iced.iter().copied().cycle().take(if iced.is_empty() { 0 } else { extra });
        menu.iter().copied().chain(cold).collect()
    }

    pub(crate) fn blows_in(&self, material: Material) -> bool {
        self.weather().brings(material)
    }

    /// Remembers what was in the sky for the first time.
    pub(crate) fn look_up(&mut self) {
        let sky = self.sky();
        let weather = self.weather();
        for (what, strength) in [(&*weather.memory(), weather.strength(&sky)), ("A rainbow", sky.rainbow), ("Falling stars", sky.meteors), ("Lights in the sky", sky.lights)] {
            if strength > SEEN {
                self.skills.first(what, 15.0);
            }
        }
    }

    /// Lightning tears a branch off a tree and sets it on fire.
    pub fn strike(&mut self, at: (f32, f32)) {
        let id = self.drop_at(Material::Wood, at);
        if let Some(branch) = self.loose.iter_mut().find(|l| l.id == id) {
            (branch.burning, branch.heat, branch.done) = (true, 500.0, 0.25);
        }
        self.skills.first("Struck by lightning", 15.0);
    }

    pub fn awaits_meteor(&self) -> bool {
        self.sky().meteors > 0.9 && self.omens.meteor != self.day
    }

    /// One falling star each such night comes all the way down. It is still hot.
    pub fn land_meteor(&mut self, at: (f32, f32)) {
        self.omens.meteor = self.day;
        let id = self.drop_at(Material::Skystone, at);
        self.omens.star = id;
        if let Some(stone) = self.loose.iter_mut().find(|l| l.id == id) {
            stone.heat = 420.0;
        }
    }

    pub fn awaits_rainbow(&self) -> bool {
        self.sky().rainbow > 0.4 && self.omens.rainbow != self.day
    }

    /// Opens the jar at the end of the rainbow. Returns the coins in it.
    pub fn end_rainbow(&mut self) -> u32 {
        self.omens.rainbow = self.day;
        self.coins += JAR;
        self.skills.first("The end of the rainbow", 30.0);
        JAR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hours() -> impl Iterator<Item = f32> {
        (24..96).map(|q| q as f32 / 4.0)
    }

    #[test]
    fn it_rains_on_some_days_and_never_at_first() {
        let wet = |day| hours().filter(|&h| sky(day, h).rain > 0.2).count();
        assert_eq!(wet(1) + wet(2), 0);
        let days = (3..203).filter(|&d| wet(d) > 0).count();
        assert!((55..80).contains(&days), "{days}");
    }

    #[test]
    fn two_weeks_show_every_weather() {
        for start in [3, 15, 27, 99] {
            let seen: std::collections::BTreeSet<_> = (start..start + 12).map(Weather::on).collect();
            assert_eq!(seen.len(), Weather::ALL.len(), "from day {start}");
        }
    }

    #[test]
    fn the_sky_never_jumps() {
        for day in 1..60 {
            for step in 0..1799 {
                let (a, b) = (sky(day, 6.0 + step as f32 * 0.01), sky(day, 6.01 + step as f32 * 0.01));
                let jump = [a.rain - b.rain, a.cloud - b.cloud, a.wind - b.wind, a.fog - b.fog, a.heat - b.heat, a.rainbow - b.rainbow, a.wet - b.wet].into_iter().fold(0.0, |m: f32, d| m.max(d.abs()));
                assert!(jump < 0.05, "day {day}: {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn a_rainbow_and_a_star_give_only_once_a_day() {
        let mut game = Game::new(4);
        let bow = |day| hours().find(|&h| sky(day, h).rainbow > 0.9).map(|h| (day, h));
        (game.day, game.hour) = (3..40).find_map(bow).expect("there is a rainbow");
        assert!(game.awaits_rainbow());
        game.end_rainbow();
        assert!(!game.awaits_rainbow());
        (game.day, game.hour) = ((3..60).find(|&d| sky(d, 23.0).meteors > 0.95).expect("stars fall"), 23.0);
        assert!(game.awaits_meteor());
        game.land_meteor((100.0, 100.0));
        assert!(!game.awaits_meteor());
        assert!(game.loose.iter().any(|l| l.what == Material::Skystone && l.is_hot()));
    }
}
