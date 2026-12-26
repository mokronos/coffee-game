//! What E does, depending on where you stand.

use bevy::prelude::*;
use coffee_text::{self as text, tr};
use coffee_sim::{
    beans::{Form, Variety},
    farm::Bed,
    game::Upgrade,
    gear::Part,
    material::Material,
    pack::grasp,
    pastimes::{Thing, Way},
    pottery::COALING,
    skills::Which,
};

use crate::{
    decorate::is_at_home,
    Mode, Play,
    bedtime::jump_in,
    belts::Rolling,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    games::Job,
    guests::{Guest, Phase, Request},
    matter,
    player::{Facing, Player, Rest},
    save::Opened,
    talk::{Face, Talk},
    together::{Happening, Party, joys::{self, Joy, Joys}},
    tools::{Tools, wanted},
    touch,
    sky::Critter,
    ui::{bean_icon, seed_icon},
    world::{Map, Shows, Spot, SpotKind},
};

const REACH: f32 = 21.0;
/// Seconds until something that is only there for fun can be used again.
const CALM: f32 = 0.7;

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
    /// On the bed, long before it is time to sleep.
    Bounce,
    /// Into the magic mirror.
    Mirror,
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
    /// The same for the friend at this seat.
    Hand(u8),
    /// Something nice with the friend at this seat.
    Joy(u8, Joy),
    /// Something in the valley, just for fun.
    Touch(usize, Thing),
    /// A crate or a sack with something in it.
    Open(usize),
    /// Something for the next one who opens it.
    Leave(usize),
    /// Beans into a barrel, and out of it again.
    Cask(usize),
    Uncask(usize),
    /// The axe in a stump.
    Pull(usize),
    /// The chest at home.
    Chest,
    /// A seat at the cafe.
    Chair(usize),
    Stroke(Entity),
    Dive,
    Guest(Entity, Request),
}

impl Action {
    /// What the player gets used to by doing this.
    pub fn habit(self) -> String {
        let what = match self {
            Self::Touch(_, thing) if thing.way() == Way::Touch => format!("{thing:?}"),
            Self::Touch(_, thing) => format!("{:?}", thing.way()),
            _ => format!("{self:?}"),
        };
        what.split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default().into()
    }

    /// Things on the ground.
    fn stoops(self) -> bool {
        matches!(self, Self::Plant(..) | Self::Gather(..) | Self::Search(_) | Self::Stroke(_) | Self::Unload | Self::Feed(_) | Self::Tend(_) | Self::Open(_) | Self::Leave(_))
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
            Self::Gather(..) | Self::Search(_) | Self::Unload | Self::Stroke(_) | Self::Open(_) | Self::Leave(_) | Self::Cask(_) | Self::Uncask(_) => 0.44,
            Self::Feed(_) | Self::Tend(_) => 0.4,
            Self::Hand(_) => 0.3,
            Self::LightKiln | Self::OpenKiln | Self::MakeCharcoal | Self::Stamp(_) => 0.3,
            Self::Mend | Self::Pull(_) => 0.6,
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
        .add_observer(|_: On<Opened>, mut seed: ResMut<Seed>, mut swing: ResMut<Swing>| (seed.0, swing.0) = (Variety::Valley, None))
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
                return say(Action::Pick(i), tr!("verb-pick"));
            }
            if plot.is_thirsty() {
                return say(Action::Water(i), tr!("verb-water"));
            }
            if plot.bush.is_none() {
                if play.seeds(seed.0) == 0 {
                    seed.0 = Variety::ALL.into_iter().find(|&v| play.seeds(v) > 0)?;
                }
                let others = Variety::ALL.iter().filter(|&&v| play.seeds(v) > 0).count() > 1;
                let label = if others { tr!("verb-plant-choice", variety = seed.0.name()) } else { tr!("verb-plant", variety = seed.0.name()) };
                return Some((Action::Plant(i, seed.0), label));
            }
            let food = play.plant_food().filter(|_| plot.is_hungry())?;
            Some((Action::Feed(i), tr!("verb-give", what = text::inside(food.name()))))
        }
        SpotKind::Wild if play.wild[i] == 0 => say(Action::PickWild(i), tr!("verb-pick")),
        SpotKind::Wash if has(Form::Cherry) => say(Action::Wash, tr!("verb-wash")),
        SpotKind::Bed => {
            let bed: &Bed = play.beds.get(i)?;
            match bed.beans {
                None if has(Form::Washed) => say(Action::Spread(i), tr!("verb-spread")),
                Some(_) if bed.is_dry() => say(Action::Collect(i), tr!("verb-collect")),
                Some(_) if bed.wants_turning() => say(Action::Rake(i), tr!("verb-turn")),
                _ => None,
            }
        }
        SpotKind::Roast if play.leaky => match play.patch() {
            Some(patch) => Some((Action::Mend, tr!("verb-mend", what = text::inside(patch.name())))),
            None => say(Action::Mend, tr!("verb-cannot-mend")),
        },
        SpotKind::Roast if has(Form::Green) => say(Action::Roast, tr!("verb-roast")),
        SpotKind::Brew if play.cup.is_none() => say(Action::Brew, tr!("verb-brew")),
        SpotKind::Page if play.is_hidden(i) => say(Action::Search(i), tr!("verb-search")),
        SpotKind::Sign => say(Action::Sign, if play.open { tr!("verb-close") } else { tr!("verb-open") }),
        SpotKind::Market => say(Action::Market, tr!("verb-shop")),
        SpotKind::WaterBed if play.can_sleep() => say(Action::Sleep, tr!("verb-sleep")),
        SpotKind::WaterBed => say(Action::Bounce, tr!("verb-bounce")),
        SpotKind::Mirror if play.has(Upgrade::Mirror) => say(Action::Mirror, tr!("verb-mirror")),
        SpotKind::Forage => {
            let item = spot.item.filter(|&item| play.is_lying_there(i, item))?;
            say(Action::Gather(i, item), if matches!(item, Material::Clay | Material::Kaolin) { tr!("verb-dig") } else { tr!("verb-pick-up") })
        }
        SpotKind::Wheel => say(Action::Throw, tr!("verb-throw")),
        SpotKind::Kiln if play.kiln.is_finished() => say(Action::OpenKiln, tr!("verb-open")),
        SpotKind::Kiln if !play.kiln.pots.is_empty() && play.kiln.hours_left.is_none() => say(Action::LightKiln, tr!("verb-kiln")),
        SpotKind::Kiln if play.can_make_charcoal() => Some((Action::MakeCharcoal, tr!("verb-charcoal", wood = COALING))),
        SpotKind::Workbench => say(Action::Build, tr!("verb-build")),
        SpotKind::Board => say(Action::Board, tr!("verb-read")),
        SpotKind::Bench => say(Action::Rest, tr!("verb-rest")),
        SpotKind::Stones if play.can_light_lanterns() && play.hour >= 18.0 => say(Action::Lanterns, tr!("verb-lanterns")),
        SpotKind::Stones => say(Action::Learn, tr!("verb-learn")),
        SpotKind::Tree if play.cup.is_none() && play.can_fell(i) => Some((Action::Fell(i), wanted(play, spot.item?, Part::Axe).unwrap_or(tr!("verb-chop").into()))),
        SpotKind::Rock if play.cup.is_none() && play.can_open(i) => Some((Action::OpenRock(i), wanted(play, spot.item?, Part::Pick).unwrap_or(tr!("verb-mine").into()))),
        SpotKind::Spring => say(Action::Bathe, tr!("verb-bathe")),
        SpotKind::Forge => say(Action::Forge, tr!("verb-forge")),
        SpotKind::Store if play.is_laden() => say(Action::Unload, tr!("verb-unload")),
        SpotKind::Store => say(Action::Chest, tr!("verb-chest")),
        SpotKind::Cat => say(Action::Pet, tr!("verb-pet")),
        _ => None,
    }
}

/// What a new thing needs to be explained with.
fn hint(play: &Play, spot: &Spot, action: Action) -> Option<&'static str> {
    let too_hard = |tool| spot.item.is_some_and(|item| wanted(play, item, tool).is_some());
    match action {
        Action::Fell(_) if too_hard(Part::Axe) => None,
        Action::OpenRock(_) if too_hard(Part::Pick) => None,
        Action::Fell(_) | Action::OpenRock(_) => Some(tr!("hint-swing")),
        Action::Rest => Some(tr!("hint-rest")),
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
    party: Res<Party>,
    joys: Res<Joys>,
    mut seed: ResMut<Seed>,
    mut offer: ResMut<Offer>,
) {
    if controls.just_pressed(Control::Swap) {
        let from = Variety::ALL.iter().position(|&v| v == seed.0).unwrap_or(0);
        if let Some(next) = (1..=3).map(|k| Variety::ALL[(from + k) % 3]).find(|&v| play.seeds(v) > 0) {
            seed.0 = next;
        }
    }
    if joys.is_on() {
        *offer = Offer::default();
        return;
    }
    let ahead = player.at + [Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X, Vec2::X][player.facing as usize] * 6.0;
    let mut best = REACH;
    *offer = Offer::default();
    if rolling.0.is_some() {
        return;
    }
    if player.rest.is_some() {
        *offer = Offer { action: Some(Action::Rise), label: tr!("verb-rise").into(), at: player.at, height: 44.0 + player.rest.map_or(0.0, |rest| rest.height), quiet: !play.is_new_to("Rise"), ..default() };
        return;
    }
    let pick_up = || {
        let (reach, _) = grasp(play.gear(Part::Frame));
        let loose = play.nearest(player.at.into(), reach, |l| !l.is_hot())?;
        Some(Offer { action: Some(Action::PickUp(loose.id)), label: tr!("verb-pick-up").into(), at: Vec2::new(loose.x, loose.y), height: 26.0, ..default() })
    };
    if player.swimming {
        if player.under <= 0.0 && !player.hidden {
            *offer = pick_up().or_else(|| touch::offer(&map, &play, &player, ahead, &guests, &critters)).unwrap_or_default();
        }
        return;
    }
    if let Some(fire) = play.nearest(player.at.into(), REACH, |l| l.burning) {
        *offer = Offer { action: Some(Action::Stamp(fire.id)), label: tr!("verb-stamp").into(), at: Vec2::new(fire.x, fire.y), height: 30.0, ..default() };
        return;
    }
    for spot in &map.spots {
        let distance = match spot.kind {
            SpotKind::Tree => 1.3 * around(spot, 11.0, player.at),
            SpotKind::Rock => 1.3 * around(spot, 22.0, player.at),
            _ => ahead.distance(spot.stand()).min(player.at.distance(spot.stand())),
        };
        if distance < best
            && let Some((action, label)) = chore(&play, &mut seed, spot)
        {
            best = distance;
            let (at, height) = float(spot);
            *offer = Offer { action: Some(action), hint: hint(&play, spot, action), label, at, height, quiet: matches!(action, Action::Bounce | Action::Chest) };
        }
    }
    // Whatever lies at the feet of a tree goes first.
    if matches!(offer.action, Some(Action::Fell(_) | Action::OpenRock(_)))
        && let Some(loose) = pick_up()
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
        && play.cup.is_some()
        && let Some((seat, mate, at)) = joys::friend(&party, player.at, |_| true)
    {
        let name = mate.name.as_str();
        let (action, label) = if mate.carries() { (Action::Joy(seat, Joy::Clink), tr!("verb-clink", name = name)) } else { (Action::Hand(seat), tr!("verb-hand", name = name)) };
        *offer = Offer { action: Some(action), label, at, height: 62.0, ..default() };
    }
    if offer.action.is_none()
        && let Some(loose) = pick_up()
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
        *offer = Offer { action: Some(Action::Drink), label: tr!("verb-drink").into(), at: player.at, height: 44.0, quiet: true, hint: None };
    }
    if offer.action.is_none()
        && let Some(quiet) = touch::offer(&map, &play, &player, ahead, &guests, &critters)
    {
        *offer = quiet;
    }
    if offer.action.is_none()
        && let Some((seat, mate, at)) = joys::friend(&party, player.at, |_| true)
    {
        *offer = Offer { action: Some(Action::Joy(seat, Joy::Hug)), label: tr!("verb-hug", name = mate.name.as_str()), at, height: 62.0, quiet: true, hint: None };
    }
}

fn begin(time: Res<Time>, mut calm: Local<f32>, controls: Res<Controls>, offer: Res<Offer>, mut play: ResMut<Play>, mut swing: ResMut<Swing>, mut player: Single<&mut Player>) {
    *calm -= time.delta_secs();
    // Axe and pickaxe follow the button, see tools.rs, and so does the pack, see bag.rs.
    let Some(action) = offer.action.filter(|a| swing.0.is_none() && !matches!(a, Action::Fell(_) | Action::OpenRock(_) | Action::PickUp(_))) else { return };
    if !(controls.just_pressed(Control::Use) || (controls.pressed(Control::Use) && action.repeats())) {
        return;
    }
    if offer.quiet {
        if *calm > 0.0 {
            return;
        }
        *calm = CALM;
    }
    if action.effort() > 0.0 {
        player.busy = action.effort();
        player.stoops = action.stoops();
        let towards = offer.at - Vec2::Y * 4.0 - player.at;
        if towards.length() > 7.0 {
            player.facing = Facing::towards(towards);
        }
    }
    play.get_used_to(&action.habit());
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
    (mut party, mut joys): (ResMut<Party>, ResMut<Joys>),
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
            fx.text(at, tr!("turned"), gold);
        }
        Action::Collect(i) => {
            if let Some(beans) = play.collect(i) {
                fx.sounds.play("pickup");
                fx.puff(Puff::Bean, at, 18.0, 16);
                bounce(&mut fx, Shows::Bed(i));
                fx.gain(at, &bean_icon(&beans), beans.amount);
            }
        }
        Action::Sign => {
            play.open = !play.open;
            fx.sounds.play("sign_flip");
            bounce(&mut fx, Shows::Sign);
            fx.puff(Puff::Spark, at, 20.0, if play.open { 18 } else { 4 });
            fx.text(at, if play.open { tr!("sign-opened") } else { tr!("sign-closed") }, gold);
            if play.open {
                player.cheer = 0.9;
            }
        }
        Action::Pet => {
            fx.sounds.play("purr");
            for _ in 0..3 {
                fx.icon(at, "heart");
            }
            let purr = fx.dice.0.choose(&tr!("purrs").lines().collect::<Vec<_>>());
            fx.text(at, purr, gold);
        }
        Action::Wash => next.set(Mode::Wash),
        Action::Roast => next.set(Mode::Roast),
        Action::Brew => next.set(Mode::Bench),
        Action::Market => next.set(Mode::Market),
        Action::Sleep => next.set(Mode::Night),
        Action::Bounce => jump_in(&mut fx.commands, &map, &party, &mut player),
        Action::Mirror => next.set(Mode::Mirror),
        Action::Gather(i, item) => {
            let amount = play.gather(i, item);
            let (sound, puff) = match item {
                Material::Clay | Material::Kaolin => ("dig", Puff::Soil),
                Material::Stone => ("pickup", Puff::Dust),
                _ => ("pickup", Puff::Leaf),
            };
            fx.sounds.play(sound);
            fx.puff(puff, at, 4.0, 12);
            fx.gain(at, item.id(), amount);
            play.find(item, amount, at.into());
        }
        Action::Search(i) => {
            let Some(recipe) = play.search(i) else { return };
            let pieces = play.pieces(recipe.drink);
            let text = match recipe.pieces() {
                1 => tr!("found-page-whole").into(),
                whole if pieces < whole => tr!("found-page-part", pieces = pieces, whole = whole),
                _ => tr!("found-page-last").to_string(),
            };
            fx.sounds.play("paper_found");
            fx.puff(Puff::Leaf, at, 10.0, 16);
            fx.puff(Puff::Spark, at, 16.0, 12);
            fx.commands.insert_resource(Talk { face: Face::Thing("letter".into()), name: tr!("found-page").into(), role: tr!("found-page.role").into(), hearts: None, page: Some((recipe, pieces)), text });
            next.set(Mode::Talk);
        }
        Action::Throw => next.set(Mode::Potter),
        Action::LightKiln => {
            if play.light_kiln() {
                fx.sounds.play("kiln_light");
                fx.puff(Puff::Ember, at, 14.0, 26);
                fx.puff(Puff::Smoke, at, 70.0, 6);
                fx.text(at, tr!("ready-soon"), gold);
            } else {
                fx.sounds.play("ui_no");
                fx.text(at, tr!("needs-wood"), gold);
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
                fx.gain(at, material.id(), amount);
            }
            if !cups.is_empty() {
                fx.text(at, tr!("on-the-shelf"), gold);
            }
        }
        Action::Build => next.set(Mode::Carpenter),
        Action::Board => next.set(Mode::Board),
        Action::Rest => {
            fx.sounds.play("sit");
            player.settle(at + Vec2::Y, Rest { pose: "sit", height: 5.0, flies: true });
        }
        Action::Rise => player.stand_up(),
        Action::Touch(i, Thing::Lantern) => {
            fx.commands.run_system_cached_with(touch::light, (i, at));
            party.tell(Happening::Lantern(i));
        }
        Action::Touch(i, _) => touch::touch(&mut fx, &mut play, &map, &mut player, i, at),
        Action::Open(i) => {
            if let Some(talk) = touch::open(&mut fx, &mut play, &map, i) {
                fx.commands.insert_resource(talk);
                next.set(Mode::Talk);
            }
        }
        Action::Leave(i) => touch::leave(&mut fx, &mut play, &map.things[i]),
        Action::Cask(i) | Action::Uncask(i) => touch::cask(&mut fx, &mut play, &map.things[i]),
        Action::Pull(i) => touch::pull(&mut fx, &mut play, &map.things[i]),
        Action::Chest => next.set(Mode::Chest),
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
                    (true, 0) => tr!("hands-warm"),
                    (true, _) => tr!("fire-crackles"),
                    _ => tr!("fire-cold"),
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
                fx.text(at, tr!("ready-soon"), gold);
            }
        }
        Action::Mend => match play.mend_drum() {
            Some(patch) => {
                fx.sounds.play("place");
                fx.puff(Puff::Dust, at, 16.0, 14);
                fx.text(at, tr!("drum-holds", what = patch.name()), gold);
            }
            None => {
                fx.sounds.play("ui_no");
                fx.text(at, tr!("drum-leaks"), gold);
            }
        },
        Action::Drink => touch::drink(&mut fx, &mut play, &mut player),
        Action::Hand(seat) => {
            if let Some(cup) = play.cup.take() {
                fx.sounds.play("cup_down");
                fx.icon(at, "heart");
                party.tell(Happening::Hand(seat, cup));
            }
        }
        Action::Joy(seat, joy) => joys.want(seat, joy),
        Action::PickUp(_) => {}
        Action::Dive => touch::dive(&mut fx, &mut player),
        Action::Lanterns => {
            party.tell(Happening::Festival);
            next.set(Mode::Story);
        }
        Action::Fell(_) | Action::OpenRock(_) => {}
        Action::Bathe => {
            if play.bathe() {
                touch::remember(&mut fx, &mut play, "spring", "drop", tr!("bathed"));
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
                fx.gain(at, material.id(), out.iter().filter(|m| **m == material).count());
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
    let way = |kind| text::said("way", Map::bearing(cafe, map.spot(kind, 0).at()), "of");
    let beans = play.pantry.iter().map(|b| {
        let (id, name, text) = match b.form {
            Form::Cherry => ("cherry", tr!("new-cherry"), tr!("new-cherry.about", way = way(SpotKind::Wash))),
            Form::Unripe => ("unripe", tr!("new-unripe"), tr!("new-unripe.about").to_string()),
            Form::Washed => ("washed", tr!("new-washed"), tr!("new-washed.about", way = way(SpotKind::Bed))),
            Form::Green => ("green", tr!("new-green"), tr!("new-green.about", way = way(SpotKind::Roast))),
            Form::Roasted(_) => ("roasted", tr!("new-roasted"), tr!("new-roasted.about").to_string()),
        };
        (id, bean_icon(b), name, text)
    });
    let heavy = play.loose.first().map(|_| ("pack", "pack".to_string(), tr!("new-pack"), tr!("new-pack.about", way = way(SpotKind::Forge))));
    let copper = (play.materials(Material::Copper) > 0).then(|| ("copper", "copper".to_string(), tr!("new-copper"), tr!("new-copper.about", about = Material::Copper.about())));
    let cup = play.cupboard.first().map(|_| ("cup", "vase".to_string(), tr!("new-cup"), tr!("new-cup.about").to_string()));
    let stored = play.storage.first().map(|_| ("furniture", "hammer".to_string(), tr!("new-furniture"), tr!("new-furniture.about").to_string()));
    let seed = play.seeds.iter().find(|(id, n)| **id > 0 && **n > 0).map(|(id, _)| ("seed", seed_icon(Variety::ALL[*id as usize]), tr!("new-seed"), tr!("new-seed.about").to_string()));
    let grown = Which::all().any(|w| play.skills.points(w) > 0).then(|| ("points", "wish".to_string(), tr!("new-points"), tr!("new-points.about").to_string()));
    let Some((id, icon, name, text)) = beans.chain(heavy).chain(copper).chain(cup).chain(stored).chain(seed).chain(grown).find(|(id, ..)| !play.knows(id)) else { return };
    commands.insert_resource(Talk { face: Face::Thing(icon), name: name.into(), role: tr!("new-thing").into(), hearts: None, page: None, text });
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
        if is_at_home(player.at) {
            next.set(Mode::Decorate);
        } else {
            fx.sounds.play("ui_no");
            fx.text(player.at, tr!("only-at-cafe"), Color::srgb_u8(0xff, 0xe5, 0x8a));
        }
    }
}
