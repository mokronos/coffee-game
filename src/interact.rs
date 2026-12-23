//! What E does, depending on where you stand.

use bevy::prelude::*;
use coffee_sim::{
    beans::{Form, Variety},
    decor::GROUNDS,
    farm::Bed,
    game::BEDTIME,
    gear::Part,
    material::Material,
    pack::grasp,
    pastimes::Thing,
    pottery::COALING,
    skills::Which,
};

use crate::{
    Mode, Play,
    bag::Backpack,
    belts::Rolling,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    games::Job,
    guests::{Guest, Phase, Request},
    matter,
    player::{Facing, Player, Rest},
    talk::{Face, Talk},
    tools::Tools,
    touch,
    sky::Critter,
    ui::{bean_icon, seed_icon},
    world::{Map, Shows, Spot, SpotKind},
};

const REACH: f32 = 21.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Plant(usize, Variety),
    Water(usize),
    Pick(usize),
    PickWild(usize),
    Wash,
    Spread(usize),
    Rake(usize),
    Collect(usize),
    Roast,
    Brew,
    Sign,
    Market,
    Sleep,
    /// The bed is made, but it is far too early.
    TooEarly,
    Pet,
    Gather(usize, Material),
    Search(usize),
    Throw,
    LightKiln,
    OpenKiln,
    Build,
    Board,
    Rest,
    /// Getting up again.
    Rise,
    Lanterns,
    Fell(usize),
    OpenRock(usize),
    Bathe,
    /// Learning at the six stones.
    Learn,
    Forge,
    /// Emptying the pack into a chest.
    Unload,
    /// Something that lies around. The pack takes it while E is held, see bag.rs.
    PickUp(u32),
    /// Putting out something that burns.
    Stamp(u32),
    /// A campfire.
    Tend(usize),
    /// Compost or ash for a bush.
    Feed(usize),
    /// Wood in the kiln, without any air.
    MakeCharcoal,
    /// A hole in the drum of the roaster.
    Mend,
    /// The cup in your own hands.
    Drink,
    /// Something in the valley, just for fun.
    Touch(usize),
    /// A seat at the cafe.
    Chair(usize),
    Stroke(Entity),
    Dive,
    Guest(Entity, Request),
}

impl Action {
    /// What the player gets used to by doing this.
    pub fn habit(self, label: &str) -> String {
        match self {
            Self::Touch(_) => label.into(),
            _ => format!("{self:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default().into(),
        }
    }

    /// Things on the ground.
    fn stoops(self) -> bool {
        matches!(self, Self::Plant(..) | Self::Gather(..) | Self::Search(_) | Self::Stroke(_) | Self::Unload | Self::Feed(_) | Self::Tend(_))
    }

    /// Quick chores repeat while E is held.
    fn repeats(self) -> bool {
        matches!(self, Self::Plant(..) | Self::Water(_) | Self::Rake(_) | Self::Collect(_) | Self::Spread(_) | Self::Feed(_))
    }

    /// Chores that need a swing before something happens.
    fn effort(self) -> f32 {
        match self {
            Self::Plant(..) | Self::Water(_) | Self::Collect(_) | Self::Spread(_) => 0.34,
            Self::Rake(_) => 0.6,
            Self::Gather(..) | Self::Search(_) | Self::Unload | Self::Stroke(_) => 0.44,
            Self::Feed(_) | Self::Tend(_) => 0.4,
            Self::LightKiln | Self::OpenKiln | Self::MakeCharcoal | Self::Stamp(_) => 0.3,
            Self::Mend => 0.6,
            _ => 0.0,
        }
    }
}

/// The best thing to do from here, with its label and where to point the marker.
#[derive(Resource, Default)]
pub struct Offer {
    pub action: Option<Action>,
    pub label: String,
    /// Said instead of the label while it is new.
    pub hint: Option<&'static str>,
    pub at: Vec2,
    /// How high the prompt floats above it.
    pub height: f32,
    /// Only shown to somebody who stands still.
    pub quiet: bool,
}

#[derive(Resource)]
pub struct Seed(pub Variety);

#[derive(Resource, Default)]
pub struct Swing(Option<(Action, Vec2, f32)>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Offer>()
        .init_resource::<Swing>()
        .insert_resource(Seed(Variety::Valley))
        .add_systems(Update, (offer, begin, finish, explain, shortcuts).chain().run_if(in_state(Mode::World)));
}

fn chore(play: &Play, seed: &mut Seed, spot: &Spot) -> Option<(Action, String)> {
    let i = spot.index;
    let has = |form: Form| play.pantry.count(|f| f == form) > 0;
    let say = |action, text: &str| Some((action, text.to_string()));
    match spot.kind {
        SpotKind::Plot => {
            let plot = play.plots.get(i)?;
            if plot.is_ripe() {
                return say(Action::Pick(i), "Pick");
            }
            if plot.is_thirsty() {
                return say(Action::Water(i), "Water");
            }
            if plot.bush.is_none() {
                if play.seeds(seed.0) == 0 {
                    seed.0 = Variety::ALL.into_iter().find(|&v| play.seeds(v) > 0)?;
                }
                let others = Variety::ALL.iter().filter(|&&v| play.seeds(v) > 0).count() > 1;
                let hint = if others { "  (Q: other)" } else { "" };
                return Some((Action::Plant(i, seed.0), format!("Plant {}{hint}", seed.0.name())));
            }
            let food = play.plant_food().filter(|_| plot.is_hungry())?;
            Some((Action::Feed(i), format!("Give it {}", food.name().to_lowercase())))
        }
        SpotKind::Wild if play.wild[i] == 0 => say(Action::PickWild(i), "Pick"),
        SpotKind::Wash if has(Form::Cherry) => say(Action::Wash, "Wash"),
        SpotKind::Bed => {
            let bed: &Bed = play.beds.get(i)?;
            match bed.beans {
                None if has(Form::Washed) => say(Action::Spread(i), "Spread"),
                Some(_) if bed.is_dry() => say(Action::Collect(i), "Collect"),
                Some(_) if bed.wants_turning() => say(Action::Rake(i), "Turn"),
                _ => None,
            }
        }
        SpotKind::Roast if play.leaky => match play.patch() {
            Some(patch) => Some((Action::Mend, format!("Mend it with {}", patch.name().to_lowercase()))),
            None => say(Action::Mend, "Needs a brick, clay or a stone"),
        },
        SpotKind::Roast if has(Form::Green) => say(Action::Roast, "Roast"),
        SpotKind::Brew if play.cup.is_none() => say(Action::Brew, "Make coffee"),
        SpotKind::Page if play.is_hidden(i) => say(Action::Search(i), "Reach in"),
        SpotKind::Sign => say(Action::Sign, if play.open { "Close" } else { "Open" }),
        SpotKind::Market => say(Action::Market, "Shop"),
        SpotKind::Home if play.can_sleep() => say(Action::Sleep, "Sleep"),
        SpotKind::Home => say(Action::TooEarly, "Sleep"),
        SpotKind::Forage => {
            let item = spot.item.filter(|&item| play.is_lying_there(i, item))?;
            say(Action::Gather(i, item), if matches!(item, Material::Clay | Material::Kaolin) { "Dig" } else { "Pick up" })
        }
        SpotKind::Wheel => say(Action::Throw, "Make a cup"),
        SpotKind::Kiln if play.kiln.is_finished() => say(Action::OpenKiln, "Open"),
        SpotKind::Kiln if !play.kiln.pots.is_empty() && play.kiln.hours_left.is_none() => say(Action::LightKiln, "Light, for 2 wood"),
        SpotKind::Kiln if play.can_make_charcoal() => Some((Action::MakeCharcoal, format!("Make charcoal, for {COALING} wood"))),
        SpotKind::Workbench => say(Action::Build, "Build"),
        SpotKind::Board => say(Action::Board, "Read"),
        SpotKind::Bench => say(Action::Rest, "Rest"),
        SpotKind::Stones if play.can_light_lanterns() && play.hour >= 18.0 => say(Action::Lanterns, "Call the lanterns"),
        SpotKind::Stones => say(Action::Learn, "Listen"),
        SpotKind::Tree if play.cup.is_none() && play.can_fell(i) => say(Action::Fell(i), "Chop"),
        SpotKind::Rock if play.cup.is_none() && play.can_open(i) => say(Action::OpenRock(i), "Mine"),
        SpotKind::Spring => say(Action::Bathe, "Bathe"),
        SpotKind::Forge => say(Action::Forge, "Forge"),
        SpotKind::Store if play.is_laden() => say(Action::Unload, "Unload"),
        SpotKind::Cat => say(Action::Pet, "Pet"),
        _ => None,
    }
}

/// What a new thing needs to be explained with.
fn hint(action: Action) -> Option<&'static str> {
    match action {
        Action::Fell(_) | Action::OpenRock(_) => Some("Hold, and let go on the glint"),
        Action::Rest => Some("Rest, and let time pass"),
        _ => None,
    }
}

/// Where the prompt belongs: at small things themselves, or above whoever stands at a big one.
fn float(spot: &Spot) -> (Vec2, f32) {
    match spot.kind {
        SpotKind::Forage | SpotKind::Cat => (spot.at(), 26.0),
        SpotKind::Plot | SpotKind::Page | SpotKind::Wild | SpotKind::Bench | SpotKind::Store => (spot.at(), 44.0),
        SpotKind::Tree | SpotKind::Rock => (spot.at(), 58.0),
        _ => (spot.stand(), 44.0),
    }
}

/// How far it is to the foot of something that can be reached from every side.
fn around(spot: &Spot, half: f32, from: Vec2) -> f32 {
    let foot = Rect::new(spot.at().x - half, spot.at().y - 9.0, spot.at().x + half, spot.at().y);
    from.distance(from.clamp(foot.min, foot.max))
}

fn offer(
    map: Res<Map>,
    play: Res<Play>,
    controls: Res<Controls>,
    player: Single<&Player>,
    guests: Query<(Entity, &Guest)>,
    critters: Query<(Entity, &Critter)>,
    rolling: Res<Rolling>,
    pack: Res<Backpack>,
    mut seed: ResMut<Seed>,
    mut offer: ResMut<Offer>,
) {
    if controls.just_pressed(Control::Swap) {
        let from = Variety::ALL.iter().position(|&v| v == seed.0).unwrap_or(0);
        if let Some(next) = (1..=3).map(|k| Variety::ALL[(from + k) % 3]).find(|&v| play.seeds(v) > 0) {
            seed.0 = next;
        }
    }
    let ahead = player.at + [Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X, Vec2::X][player.facing as usize] * 6.0;
    let mut best = REACH;
    *offer = Offer::default();
    if rolling.0.is_some() {
        return;
    }
    if player.rest.is_some() {
        *offer = Offer { action: Some(Action::Rise), label: "Get up".into(), at: player.at, height: 44.0 + player.rest.map_or(0.0, |rest| rest.height), quiet: !play.is_new_to("Rise"), ..default() };
        return;
    }
    let pick_up = |all: bool| {
        let (reach, _) = grasp(play.gear(Part::Frame));
        let loose = play.nearest(player.at.into(), reach, |l| !l.is_hot() && (all || pack.takes(&play, l.what)))?;
        Some(Offer { action: Some(Action::PickUp(loose.id)), label: "Pick up".into(), at: Vec2::new(loose.x, loose.y), height: 26.0, ..default() })
    };
    if player.swimming {
        if player.under <= 0.0 && !player.hidden {
            *offer = pick_up(true).or_else(|| touch::offer(&map, &player, ahead, &guests, &critters)).unwrap_or_default();
        }
        return;
    }
    if let Some(fire) = play.nearest(player.at.into(), REACH, |l| l.burning) {
        *offer = Offer { action: Some(Action::Stamp(fire.id)), label: "Stamp it out".into(), at: Vec2::new(fire.x, fire.y), height: 30.0, ..default() };
        return;
    }
    for spot in &map.spots {
        let distance = match spot.kind {
            SpotKind::Tree => 1.4 * around(spot, 11.0, player.at),
            SpotKind::Rock => 1.4 * around(spot, 22.0, player.at),
            _ => ahead.distance(spot.stand()).min(player.at.distance(spot.stand())),
        };
        if distance < best
            && let Some((action, label)) = chore(&play, &mut seed, spot)
        {
            best = distance;
            let (at, height) = float(spot);
            *offer = Offer { action: Some(action), label, hint: hint(action), at, height, quiet: matches!(action, Action::TooEarly) };
        }
    }
    // Whatever lies at the feet of a tree goes first.
    if matches!(offer.action, Some(Action::Fell(_) | Action::OpenRock(_)))
        && let Some(loose) = pick_up(false)
    {
        *offer = loose;
    }
    for (entity, guest) in &guests {
        // The counter is between you and the queue, so guests can be reached from further away.
        let reach = if matches!(guest.phase, Phase::Ordering) { 3.0 } else { 1.15 };
        let distance = player.at.distance(guest.at) / reach;
        if distance < best
            && let Some((request, label)) = guest.request(&play)
        {
            best = distance;
            *offer = Offer { action: Some(Action::Guest(entity, request)), label, at: guest.at.with_y(guest.at.y.max(player.at.y)), height: -10.0, ..default() };
        }
    }
    if offer.action.is_none()
        && let Some(loose) = pick_up(true)
    {
        *offer = loose;
    }
    let fire = play.fires.iter().position(|f| (ahead - Vec2::new(f.x, f.y - 3.0)).abs().cmplt(Vec2::new(27.0, 20.0)).all());
    if offer.action.is_none()
        && let Some(i) = fire
    {
        let (label, quiet) = matter::verb(&play, i);
        *offer = Offer { action: Some(Action::Tend(i)), label: label.into(), at: Vec2::new(play.fires[i].x, play.fires[i].y), height: 42.0, quiet, hint: None };
    }
    // Nobody drinks what a guest is waiting for.
    if offer.action.is_none() && play.cup.is_some() && !guests.iter().any(|(_, g)| g.has_ordered()) {
        *offer = Offer { action: Some(Action::Drink), label: "Drink it yourself".into(), at: player.at, height: 44.0, quiet: true, hint: None };
    }
    if offer.action.is_none()
        && let Some(quiet) = touch::offer(&map, &player, ahead, &guests, &critters)
    {
        *offer = quiet;
    }
}

fn begin(controls: Res<Controls>, offer: Res<Offer>, mut play: ResMut<Play>, mut swing: ResMut<Swing>, mut player: Single<&mut Player>) {
    // Axe and pickaxe follow the button, see tools.rs, and so does the pack, see bag.rs.
    let Some(action) = offer.action.filter(|a| swing.0.is_none() && !matches!(a, Action::Fell(_) | Action::OpenRock(_) | Action::PickUp(_))) else { return };
    if !(controls.just_pressed(Control::Use) || (controls.pressed(Control::Use) && action.repeats())) {
        return;
    }
    if action.effort() > 0.0 {
        player.busy = action.effort();
        player.stoops = action.stoops();
        let towards = offer.at - Vec2::Y * 4.0 - player.at;
        if towards.length() > 7.0 {
            player.facing = Facing::towards(towards);
        }
    }
    play.get_used_to(&action.habit(&offer.label));
    swing.0 = Some((action, offer.at, action.effort() * 0.55));
}

fn finish(
    time: Res<Time>,
    mut swing: ResMut<Swing>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut requests: MessageWriter<Asked>,
    mut player: Single<&mut Player>,
    things: Query<(Entity, &Shows)>,
    mut critters: Query<&mut Critter>,
    map: Res<Map>,
    mut fx: Fx,
) {
    let Some((action, at, left)) = &mut swing.0 else { return };
    *left -= time.delta_secs();
    if *left > 0.0 {
        return;
    }
    let (action, at) = (*action, *at);
    swing.0 = None;
    let bounce = |fx: &mut Fx, wanted: Shows| {
        if let Some((entity, _)) = things.iter().find(|(_, shows)| **shows == wanted) {
            fx.squash(entity);
        }
    };
    let gold = Color::srgb_u8(0xff, 0xe5, 0x8a);
    match action {
        Action::Plant(i, variety) => {
            play.plant(i, variety);
            fx.sounds.play("plant");
            fx.puff(Puff::Soil, at, 2.0, 12);
            fx.puff(Puff::Leaf, at, 6.0, 4);
            bounce(&mut fx, Shows::Bush(i));
        }
        Action::Water(i) => {
            fx.sounds.play("water_pour");
            for wet in play.water(i) {
                fx.puff(Puff::Water, map.spot(SpotKind::Plot, wet).at() - Vec2::Y * 2.0, 22.0, 14);
                bounce(&mut fx, Shows::Bush(wet));
            }
        }
        Action::Pick(i) => {
            fx.commands.insert_resource(Job::Field(i));
            next.set(Mode::Pick);
        }
        Action::PickWild(i) => {
            fx.commands.insert_resource(Job::Wild(i));
            next.set(Mode::Pick);
        }
        Action::Spread(i) => {
            if let Some(stack) = play.pantry.stacks(|f| f == Form::Washed).first().copied() {
                play.spread(i, stack.variety);
                fx.sounds.play("spread");
                fx.puff(Puff::Bean, at, 18.0, 22);
                bounce(&mut fx, Shows::Bed(i));
            }
        }
        Action::Rake(i) => {
            play.rake(i);
            fx.sounds.play("rake");
            for dx in [-22.0, 0.0, 22.0] {
                fx.puff(Puff::Bean, at + Vec2::X * dx, 18.0, 7);
            }
            bounce(&mut fx, Shows::Bed(i));
            fx.text(at, "Turned!", gold);
        }
        Action::Collect(i) => {
            if let Some(beans) = play.collect(i) {
                fx.sounds.play("pickup");
                fx.puff(Puff::Bean, at, 18.0, 16);
                bounce(&mut fx, Shows::Bed(i));
                fx.text(at, format!("+{} {}", beans.amount, beans.name()), gold);
            }
        }
        Action::Sign => {
            play.open = !play.open;
            fx.sounds.play("sign_flip");
            bounce(&mut fx, Shows::Sign);
            fx.puff(Puff::Spark, at, 20.0, if play.open { 18 } else { 4 });
            fx.text(at, if play.open { "Open!" } else { "Closed" }, gold);
            if play.open {
                player.cheer = 0.9;
            }
        }
        Action::Pet => {
            fx.sounds.play("purr");
            for _ in 0..3 {
                fx.icon(at, "heart");
            }
            let purr = ["Prrrr.", "Mrrp?", "The cat allows it.", "Prrrrrrr."][fx.dice.0.index(4)];
            fx.text(at, purr, gold);
        }
        Action::Wash => next.set(Mode::Wash),
        Action::Roast => next.set(Mode::Roast),
        Action::Brew => next.set(Mode::Bench),
        Action::Market => next.set(Mode::Market),
        Action::Sleep => next.set(Mode::Night),
        Action::TooEarly => {
            fx.sounds.play("ui_no");
            fx.commands.insert_resource(Talk {
                face: Face::Thing("moon".into()),
                name: "Not tired yet".into(),
                role: String::new(),
                hearts: None,
                page: None,
                text: format!("You can go to bed from {} o'clock. If you would like time to pass, sit down on a bench.", BEDTIME as u32),
            });
            next.set(Mode::Talk);
        }
        Action::Gather(i, item) => {
            let amount = play.gather(i, item);
            let (sound, puff) = match item {
                Material::Clay | Material::Kaolin => ("dig", Puff::Soil),
                Material::Stone => ("pickup", Puff::Dust),
                _ => ("pickup", Puff::Leaf),
            };
            fx.sounds.play(sound);
            fx.puff(puff, at, 4.0, 12);
            fx.text(at, format!("+{amount} {}", item.name().to_lowercase()), gold);
            play.find(item, amount, at.into());
        }
        Action::Search(i) => {
            let Some(recipe) = play.search(i) else { return };
            let pieces = play.pieces(recipe.drink);
            let text = match recipe.pieces() {
                1 => "Somebody hid it here a long time ago. It hangs at your coffee bench now, and there is a copy in the notebook.".into(),
                whole if pieces < whole => format!("Half a page, or less. The rest has to be somewhere. Piece {pieces} of {whole}."),
                _ => "That was the last piece. Now it makes sense. More or less.".to_string(),
            };
            fx.sounds.play("paper_found");
            fx.puff(Puff::Leaf, at, 10.0, 16);
            fx.puff(Puff::Spark, at, 16.0, 12);
            fx.commands.insert_resource(Talk { face: Face::Thing("letter".into()), name: "A page from a recipe book".into(), role: "found in a bush".into(), hearts: None, page: Some((recipe, pieces)), text });
            next.set(Mode::Talk);
        }
        Action::Throw => next.set(Mode::Potter),
        Action::LightKiln => {
            if play.light_kiln() {
                fx.sounds.play("kiln_light");
                fx.puff(Puff::Ember, at, 14.0, 26);
                fx.puff(Puff::Smoke, at, 70.0, 6);
                fx.text(at, "Ready in 4 hours", gold);
            } else {
                fx.sounds.play("ui_no");
                fx.text(at, "Needs 2 wood", gold);
            }
        }
        Action::OpenKiln => {
            fx.sounds.play("kiln_open");
            fx.puff(Puff::Smoke, at, 26.0, 8);
            let (cups, left) = play.open_kiln();
            for (n, pot) in cups.iter().enumerate() {
                let sprite = fx.sheets.still("wares", pot.frame());
                fx.lift(at + Vec2::X * (n as f32 * 14.0 - 34.0), sprite);
            }
            for (n, (material, amount)) in left.into_iter().filter(|l| l.1 > 0).enumerate() {
                let at = at + Vec2::new(n as f32 * 34.0 - 16.0, 26.0);
                fx.icon(at, material.id());
                fx.text(at + Vec2::Y * 26.0, format!("+{amount}"), gold);
            }
            if !cups.is_empty() {
                fx.text(at, "On your cafe's shelf!", gold);
            }
        }
        Action::Build => next.set(Mode::Carpenter),
        Action::Board => next.set(Mode::Board),
        Action::Rest => {
            fx.sounds.play("sit");
            player.settle(at + Vec2::Y, Rest { pose: "sit", height: 5.0, flies: true });
        }
        Action::Rise => player.stand_up(),
        Action::Touch(i) if map.things[i].thing == Thing::Lantern => fx.commands.run_system_cached_with(touch::light, (i, at)),
        Action::Touch(i) => touch::touch(&mut fx, &mut play, &map, &mut player, i, at),
        Action::Chair(i) => {
            fx.sounds.play("sit");
            if let Some(seat) = map.seats.get(i) {
                player.settle(*seat, Rest { pose: "sit", height: 0.0, flies: false });
            }
        }
        Action::Stroke(entity) => {
            if let Ok(mut hen) = critters.get_mut(entity) {
                hen.enjoy();
                fx.sounds.play_at("chicken", 0.5, 0.8);
                fx.icon(hen.at + Vec2::Y * 10.0, "heart");
            }
        }
        Action::Stamp(id) => matter::stamp(&mut fx, &mut play, id, at),
        Action::Tend(i) => {
            if !matter::tend(&mut fx, &mut play, i, at) {
                let line = match (play.fires[i].lit, fx.dice.0.index(2)) {
                    (true, 0) => "Your hands get warm.",
                    (true, _) => "It crackles. That is all it has to say.",
                    _ => "Cold ash. A piece of wood would help.",
                };
                fx.say(at - Vec2::Y * 4.0, line);
            }
        }
        Action::Feed(i) => {
            if play.feed(i).is_some() {
                fx.sounds.play("plant");
                fx.puff(Puff::Soil, at, 8.0, 14);
                fx.puff(Puff::Spark, at, 14.0, 6);
                bounce(&mut fx, Shows::Bush(i));
            }
        }
        Action::MakeCharcoal => {
            if play.make_charcoal() {
                fx.sounds.play("kiln_light");
                fx.puff(Puff::Smoke, at, 70.0, 12);
                fx.text(at, "Ready in 4 hours", gold);
            }
        }
        Action::Mend => match play.mend_drum() {
            Some(patch) => {
                fx.sounds.play("place");
                fx.puff(Puff::Dust, at, 16.0, 14);
                fx.text(at, format!("{} in the hole. It holds!", patch.name()), gold);
            }
            None => {
                fx.sounds.play("ui_no");
                fx.text(at, "The drum has a hole", gold);
            }
        },
        Action::Drink => touch::drink(&mut fx, &mut play, &mut player),
        Action::PickUp(_) => {}
        Action::Dive => touch::dive(&mut fx, &mut player),
        Action::Lanterns => next.set(Mode::Story),
        Action::Fell(_) | Action::OpenRock(_) => {}
        Action::Bathe => {
            if play.bathe() {
                fx.text(at, "Warm to the bones: 25% more experience until tonight", gold);
            } else {
                fx.text(at, "Still warm. And still nice.", gold);
            }
            fx.sounds.play("splash");
            fx.puff(Puff::Steam, at, 10.0, 16);
            play.bather.soak();
            player.settle(at + Vec2::Y, Rest { pose: "float", height: 0.0, flies: true });
        }
        Action::Learn => next.set(Mode::Skills),
        Action::Forge => next.set(Mode::Smithy),
        Action::Unload => {
            let out = play.unload();
            fx.sounds.play("kiln_open");
            fx.puff(Puff::Dust, at, 8.0, 10);
            for (n, material) in Material::ALL.into_iter().filter(|m| out.contains(m)).enumerate() {
                let at = at + Vec2::new(n as f32 % 4.0 * 30.0 - 45.0, (n / 4) as f32 * 36.0);
                fx.icon(at, material.id());
                fx.text(at + Vec2::Y * 26.0, format!("+{}", out.iter().filter(|m| **m == material).count()), gold);
            }
        }
        Action::Guest(entity, request) => _ = requests.write(Asked(entity, request)),
    }
}

/// The player turned to a guest.
#[derive(Message)]
pub struct Asked(pub Entity, pub Request);

/// The first time something new is in the bag, a note says what it is for.
fn explain(mut commands: Commands, mut play: ResMut<Play>, map: Res<Map>, swing: Res<Swing>, tools: Res<Tools>, mut next: ResMut<NextState<Mode>>) {
    if swing.0.is_some() || tools.is_busy() {
        return;
    }
    let cafe = map.spot(SpotKind::Brew, 0).at();
    let way = |kind| Map::bearing(cafe, map.spot(kind, 0).at());
    let beans = play.pantry.iter().map(|b| {
        let (id, name, text) = match b.form {
            Form::Cherry => ("cherry", "Coffee cherries", format!("Inside every cherry sit two coffee beans. The water mill washes them out. It turns in the river, {} of your cafe. The whole way from cherry to cup is in Alma's notebook (J).", way(SpotKind::Wash))),
            Form::Unripe => ("unripe", "Green cherries", "Picked too early. No good for the mill, and the birds don't want them either. Still, Alma's shopping list says \"green ones\", underlined twice.".to_string()),
            Form::Washed => ("washed", "Washed beans", format!("They are wet and a bit slippery. They want to lie in the sun, on the beds at the patio {} of your cafe, and be turned now and then.", way(SpotKind::Bed))),
            Form::Green => ("green", "Green coffee", format!("Dry, hard and grassy. Nobody wants to drink that yet. They need fire. The roaster stands in the brick yard, {} of your cafe.", way(SpotKind::Roast))),
            Form::Roasted(_) => ("roasted", "Roasted beans", "Ready for a cup! The coffee bench is inside your cafe. Two of Alma's pages still hang there. When you turn the sign on the terrace, guests will come.".to_string()),
        };
        (id, bean_icon(b), name, text)
    });
    let heavy = play.loose.first().map(|_| ("pack", "pack".to_string(), "Too big for a pocket", format!("Flowers, berries and crystals fit into your pockets. Logs, stones and clay go into the backpack. Hold E and walk along, and everything around you tumbles in. X throws something out again, wherever you look. I shows what is in there. The chest at your cafe takes everything, and so does the one near the forge, {} of the cafe. You can use what is in the chests at every workbench.", way(SpotKind::Forge))));
    let finds = Material::ALL.into_iter().filter(|&m| play.materials(m) > 0).map(|m| (m.id(), m.id().to_string(), m.name(), match m {
        Material::Copper => format!("{} Stand at the mill or at the patio and press R to roll one out. It lies where you walk.", m.about()),
        _ => m.about().to_string(),
    }));
    let cup = play.cupboard.first().map(|_| ("cup", "vase".to_string(), "Handmade cups", "They wait on the wall of your cafe. Guests get the one that suits their drink best, enjoy it more and pay more. You can also sell cups at the market.".to_string()));
    let stored = play.storage.first().map(|_| ("furniture", "hammer".to_string(), "A piece of furniture", "It is in your store room. Stand at your cafe and press B to put it up, move things around or change their colour.".to_string()));
    let seed = play.seeds.iter().find(|(id, n)| **id > 0 && **n > 0).map(|(id, _)| ("seed", seed_icon(Variety::ALL[*id as usize]), "A new kind of seed", "Plant it on a free plot in the field and water it every day. Q switches between your seeds.".to_string()));
    let grown = Which::all().any(|w| play.skills.points(w) > 0).then(|| ("points", "wish".to_string(), "Something has grown", format!("Everything you do teaches you something. Press K to look at your trees and let a bud grow. There is a small tree for every craft, and a great one for everything together. The great one only listens at the six stones, {} of your cafe.", way(SpotKind::Stones))));
    let Some((id, icon, name, text)) = beans.chain(heavy).chain(finds).chain(cup).chain(stored).chain(seed).chain(grown).find(|(id, ..)| !play.knows(id)) else { return };
    commands.insert_resource(Talk { face: Face::Thing(icon), name: name.into(), role: "something new".into(), hearts: None, page: None, text });
    play.learn(id);
    next.set(Mode::Talk);
}

pub fn shortcuts(controls: Res<Controls>, player: Single<&Player>, swing: Res<Swing>, rolling: Res<Rolling>, mut next: ResMut<NextState<Mode>>, mut fx: Fx) {
    // Escape puts a belt away first, and somebody with a belt in their hands does nothing else.
    if swing.0.is_some() || rolling.0.is_some() {
        return;
    }
    if controls.just_pressed(Control::Back) {
        fx.sounds.play("ui_yes");
        next.set(Mode::Paused);
    } else if controls.just_pressed(Control::Journal) {
        next.set(Mode::Notebook);
    } else if controls.just_pressed(Control::Map) {
        next.set(Mode::Chart);
    } else if controls.just_pressed(Control::Skills) {
        next.set(Mode::Skills);
    } else if controls.just_pressed(Control::Build) {
        let (x0, y0, x1, y1) = GROUNDS;
        if Rect::new(x0 as f32, y0 as f32, x1 as f32, y1 as f32).inflate(30.0).contains(player.at) {
            next.set(Mode::Decorate);
        } else {
            fx.sounds.play("ui_no");
            fx.text(player.at, "Only at your cafe", Color::srgb_u8(0xff, 0xe5, 0x8a));
        }
    }
}
