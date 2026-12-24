//! Everything there is to discover in the valley, and how much of it has turned up so far.

use coffee_text::{self as text, tr};
use crate::{
    belts::Line,
    decor::Kind,
    game::{Game, HIDDEN, Upgrade},
    gear::{Metal, Part},
    guests::{GIFT_LEVEL, VILLAGERS},
    material::Material,
    pastimes::Thing,
    pottery::{Body, Glaze, Shape, Vessel},
    recipes::{RECIPES, Source},
    skills::{Skill, Which},
    stash::KEEPSAKES,
    story::Wish,
    weather::Weather,
};

/// Something to discover. The name is kept a secret until it is found, the hint is not.
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub hint: String,
    pub found: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Chapter {
    Places,
    Pastimes,
    Sky,
    Drinks,
    Neighbours,
    Finds,
    Keepsakes,
    Crafts,
    Cups,
    Furniture,
    Contraptions,
    Forge,
    List,
}

/// What the sim cannot know by itself: the places of the map, how to get there, and where things stand.
#[derive(Default)]
pub struct Atlas {
    /// Name, and which way it is from the cafe.
    pub places: Vec<(&'static str, &'static str)>,
    pub things: Vec<(Thing, Vec<&'static str>)>,
}

/// A small tree with so many levels belongs to somebody who knows the craft.
const APPRENTICE: u32 = 5;
const MASTER: u32 = 15;
const CLOSE_FRIEND: usize = 5;

/// Things to do that are not about one object, as they are remembered.
const DEEDS: [&str; 9] = ["Pet", "Stroke", "Rest", "Bathe", "Chair", "Drink", "Tend", "Stamp", "Feed"];
const FIRSTS: [&str; 9] = ["went over the waterfall", "brought down a crystal", "dived", "left something in a crate", "filled a barrel", "aged beans in a barrel", "Struck by lightning", "The end of the rainbow", "caught a falling star"];
const NIGHTS: [&str; 3] = ["A rainbow", "Falling stars", "Lights in the sky"];

impl Chapter {
    pub const ALL: [Self; 13] = [
        Self::Places, Self::Pastimes, Self::Sky, Self::Drinks, Self::Neighbours, Self::Finds, Self::Keepsakes, Self::Crafts, Self::Cups, Self::Furniture, Self::Contraptions, Self::Forge,
        Self::List,
    ];

    pub fn name(self) -> &'static str {
        text::name("chapter", self)
    }


    pub fn icon(self) -> &'static str {
        match self {
            Self::Places => "compass",
            Self::Pastimes => "hand",
            Self::Sky => "rainbow",
            Self::Drinks => "espresso",
            Self::Neighbours => "heart",
            Self::Finds => "crystal",
            Self::Keepsakes => "letter",
            Self::Crafts => "star3",
            Self::Cups => "vase",
            Self::Furniture => "hammer",
            Self::Contraptions => "copper",
            Self::Forge => "iron",
            Self::List => "wish",
        }
    }

    pub fn about(self) -> &'static str {
        text::said("chapter", self, "about")
    }

}

fn listed(places: &[&str]) -> String {
    match places {
        [] => tr!("place-somewhere").into(),
        [one] => (*one).into(),
        [one, other] => tr!("places-two", one = *one, other = *other),
        [one, other, ..] => tr!("places-many", one = *one, other = *other),
    }
}

impl Game {
    pub fn chapter(&self, chapter: Chapter, atlas: &Atlas) -> Vec<Entry> {
        let first = |what: &str| self.skills.knows(what);
        let entry = |name: &str, hint: String, found: bool| Entry { name: name.into(), hint, found };
        match chapter {
            Chapter::Places => atlas.places.iter().map(|&(name, way)| entry(text::name("place", name), tr!("hint-place", way = text::said("way", way, "of")), first(name))).collect(),
            Chapter::Pastimes => {
                let things = atlas.things.iter().filter_map(|(thing, places)| Some(entry(thing.deed()?, tr!("hint-thing", tease = thing.tease(), places = listed(places)), first(&thing.memory()))));
                let deeds = DEEDS.iter().map(|&habit| entry(text::name("deed", habit), text::said("deed", habit, "hint").into(), self.habits.contains_key(habit)));
                things.chain(deeds).chain(FIRSTS.iter().map(|&what| entry(text::name("first", what), text::said("first", what, "hint").into(), first(what)))).collect()
            }
            Chapter::Sky => {
                let days = Weather::ALL.into_iter().map(|w| entry(w.name(), w.riddle().into(), first(&w.memory())));
                days.chain(NIGHTS.iter().map(|&what| entry(text::name("night", what), text::said("night", what, "riddle").into(), first(what)))).collect()
            }
            Chapter::Drinks => RECIPES
                .iter()
                .map(|recipe| {
                    let who = |id: &str| VILLAGERS.iter().find(|v| v.id == id).map_or(tr!("somebody"), |v| v.name());
                    let hint = match recipe.source {
                        _ if self.has_page(recipe) => tr!("hint-page", name = recipe.name()),
                        Source::Start => tr!("hint-start").into(),
                        Source::Market(_) => tr!("hint-market").into(),
                        Source::Friend(id, hearts) => tr!("hint-friend", name = who(id), hearts = hearts),
                        Source::Traveller => tr!("hint-traveller").into(),
                        Source::Hidden(1) => tr!("hint-hidden").into(),
                        Source::Hidden(whole) => tr!("hint-torn", found = self.pieces(recipe.drink), whole = whole),
                    };
                    entry(recipe.name(), hint, self.made.contains_key(&recipe.drink))
                })
                .collect(),
            Chapter::Neighbours => VILLAGERS
                .iter()
                .flat_map(|v| {
                    let (known, hearts) = (self.friendship.contains_key(v.id), self.hearts(v.id));
                    let name = if known { v.name() } else { tr!("somebody") };
                    [
                        entry(v.name(), tr!("hint-neighbour", role = v.role(), hour = v.hour as u32), known),
                        entry(&tr!("found-present", name = v.name()), tr!("hint-present", name = name, hearts = hearts, goal = GIFT_LEVEL), self.gifts.contains(v.id)),
                        entry(&tr!("found-friend", name = v.name()), tr!("hint-hearts", name = name, hearts = hearts, goal = CLOSE_FRIEND), hearts >= CLOSE_FRIEND),
                    ]
                })
                .collect(),
            Chapter::Finds => Material::ALL.into_iter().map(|m| entry(m.name(), tr!("hint-find", place = m.place()), self.knows(m.id()) || self.materials(m) > 0)).collect(),
            Chapter::Keepsakes => {
                KEEPSAKES.iter().enumerate().map(|(i, k)| entry(k.name(), tr!("hint-keepsake").into(), self.has_keepsake(i))).collect()
            }
            Chapter::Crafts => Skill::ALL
                .into_iter()
                .flat_map(|skill| {
                    let level = self.skills.level(Which::Of(skill)).level;
                    [(APPRENTICE, tr!("found-apprentice", craft = skill.name())), (MASTER, tr!("found-master", craft = skill.name()))].map(|(goal, name)| entry(&name, tr!("hint-craft", craft = skill.name(), level = level, goal = goal), level >= goal))
                })
                .collect(),
            Chapter::Cups => {
                let all = Body::ALL.into_iter().flat_map(|body| Shape::ALL.into_iter().flat_map(move |shape| Glaze::ALL.into_iter().map(move |glaze| Vessel { shape, body, glaze, quality: 1.0 })));
                all.map(|vessel| {
                    let glaze = vessel.glaze.material().map_or(tr!("glaze-none").into(), |m| text::inside(m.name()));
                    let name = vessel.name();
                    let found = first(&vessel.memory()) || self.cupboard.iter().any(|v| v.memory() == vessel.memory());
                    entry(&text::capital(&name), tr!("hint-cup", clay = vessel.body.material().name(), shape = vessel.shape.name(), glaze = glaze), found)
                })
                .collect()
            }
            Chapter::Furniture => Kind::ALL
                .into_iter()
                .map(|kind| {
                    let cost: Vec<String> = kind.cost().iter().map(|(m, n)| tr!("amount", count = *n, what = text::inside(m.name()))).collect();
                    entry(kind.name(), tr!("hint-furniture", cost = cost.join(tr!("list-and"))), self.decor.iter().chain(&self.storage).any(|p| p.kind == kind))
                })
                .collect(),
            Chapter::Contraptions => {
                let bought = Upgrade::ALL.into_iter().map(|u| entry(u.name(), tr!("hint-upgrade", coins = u.price()), self.has(u)));
                bought.chain(Line::ALL.into_iter().map(|line| entry(line.name(), tr!("hint-belt", place = line.towards()), first(&line.memory())))).collect()
            }
            Chapter::Forge => Part::ALL
                .into_iter()
                .flat_map(|part| {
                    let best = self.gear(part).map(|g| g.metal as usize);
                    Metal::ALL.map(|metal| entry(&tr!("forged", metal = metal.name(), part = text::inside(part.name())), tr!("hint-forge", part = text::inside(part.name()), ore = text::inside(metal.ore().name())), best >= Some(metal as usize)))
                })
                .collect(),
            Chapter::List => {
                let wishes = Wish::ALL.into_iter().map(|w| entry(w.name(), tr!("hint-wish", wish = w.about(), done = self.progress(w), goal = w.goal()), self.granted.contains(&w)));
                let pages = entry(tr!("found-pages"), tr!("hint-pages", found = (0..HIDDEN.len()).filter(|&i| !self.is_hidden(i)).count(), whole = HIDDEN.len()), (0..HIDDEN.len()).all(|i| !self.is_hidden(i)));
                wishes.chain([pages, entry(tr!("found-festival"), tr!("hint-festival").into(), self.festival_seen)]).collect()
            }
        }
    }

    /// How many things one has not tried yet in this area.
    pub fn untried(&self, area: &str, atlas: &Atlas) -> usize {
        atlas.things.iter().filter(|(thing, places)| thing.deed().is_some() && places.contains(&area) && !self.skills.knows(&thing.memory())).count()
    }

    /// Found and whole number of everything there is.
    pub fn discovered(&self, atlas: &Atlas) -> (usize, usize) {
        let all = Chapter::ALL.into_iter().map(|c| tally(&self.chapter(c, atlas)));
        all.fold((0, 0), |sum, one| (sum.0 + one.0, sum.1 + one.1))
    }
}

pub fn tally(entries: &[Entry]) -> (usize, usize) {
    (entries.iter().filter(|e| e.found).count(), entries.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atlas() -> Atlas {
        Atlas { places: vec![("Duck Pond", "south-west")], things: vec![(Thing::Swing, vec!["Birch Walk"]), (Thing::Campfire, vec!["Duck Pond"])] }
    }

    #[test]
    fn living_fills_the_almanac() {
        let (mut game, atlas) = (Game::new(1), atlas());
        let (before, all) = game.discovered(&atlas);
        game.visit("Duck Pond");
        game.touch(0, Thing::Swing);
        game.add_materials(Material::Berry, 1);
        game.get_used_to("Pet");
        assert_eq!(game.discovered(&atlas), (before + 4, all));
    }

    #[test]
    fn no_hint_gives_the_name_away() {
        let game = Game::new(1);
        for chapter in [Chapter::Places, Chapter::Pastimes, Chapter::Sky, Chapter::Keepsakes, Chapter::Furniture] {
            for entry in game.chapter(chapter, &atlas()).iter().filter(|e| !e.found) {
                assert!(!entry.hint.to_lowercase().contains(&entry.name.to_lowercase()), "{entry:?}");
            }
        }
    }
}
