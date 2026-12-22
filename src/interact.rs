//! What E does, depending on where you stand.

use bevy::prelude::*;
use coffee_sim::{
    beans::{Form, Variety},
    farm::Bed,
};

use crate::{
    Mode, Play,
    anim::Sheets,
    fx::{Fx, Puff},
    games::Job,
    guests::{Guest, Phase, Request},
    player::{Facing, Player},
    world::{BUBBLE_LAYER, Map, Shows, SpotKind, place},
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
    Pet,
    Guest(Entity, Request),
}

impl Action {
    /// Quick chores repeat while E is held.
    fn repeats(self) -> bool {
        matches!(self, Self::Plant(..) | Self::Water(_) | Self::Rake(_) | Self::Collect(_) | Self::Spread(_))
    }

    /// Chores that need a swing before something happens.
    fn effort(self) -> f32 {
        match self {
            Self::Plant(..) | Self::Water(_) | Self::Collect(_) | Self::Spread(_) => 0.34,
            Self::Rake(_) => 0.6,
            _ => 0.0,
        }
    }
}

/// The best thing to do from here, with its label and where to point the marker.
#[derive(Resource, Default)]
pub struct Offer {
    pub action: Option<Action>,
    pub label: String,
    at: Vec2,
}

#[derive(Resource)]
pub struct Seed(pub Variety);

#[derive(Resource, Default)]
struct Swing(Option<(Action, Vec2, f32)>);

#[derive(Component)]
struct Marker;

pub fn plugin(app: &mut App) {
    app.init_resource::<Offer>()
        .init_resource::<Swing>()
        .insert_resource(Seed(Variety::Valley))
        .add_systems(PostStartup, |mut commands: Commands, sheets: Res<Sheets>| _ = commands.spawn((Marker, sheets.looping("marker", "bob"), Transform::default())))
        .add_systems(Update, (offer, begin, finish).chain().run_if(in_state(Mode::World)))
        .add_systems(Update, point);
}

fn chore(play: &Play, seed: &mut Seed, kind: SpotKind, i: usize) -> Option<(Action, String)> {
    let has = |form: Form| play.pantry.count(|f| f == form) > 0;
    let say = |action, text: &str| Some((action, text.to_string()));
    match kind {
        SpotKind::Plot => {
            let plot = play.plots.get(i)?;
            if plot.is_ripe() {
                return say(Action::Pick(i), "Pick cherries");
            }
            if plot.is_thirsty() {
                return say(Action::Water(i), "Water");
            }
            if plot.bush.is_none() {
                if play.seeds(seed.0) == 0 {
                    seed.0 = Variety::ALL.into_iter().find(|&v| play.seeds(v) > 0)?;
                }
                let others = Variety::ALL.iter().filter(|&&v| play.seeds(v) > 0).count() > 1;
                let hint = if others { "    Q: other seed" } else { "" };
                return Some((Action::Plant(i, seed.0), format!("Plant {} seed{hint}", seed.0.name())));
            }
            None
        }
        SpotKind::Wild if play.wild[i] == 0 => say(Action::PickWild(i), "Pick wild cherries"),
        SpotKind::Wash if has(Form::Cherry) => say(Action::Wash, "Wash cherries"),
        SpotKind::Bed => {
            let bed: &Bed = play.beds.get(i)?;
            match bed.beans {
                None if has(Form::Washed) => say(Action::Spread(i), "Spread beans to dry"),
                Some(_) if bed.is_dry() => say(Action::Collect(i), "Collect dry beans"),
                Some(_) if bed.wants_turning() => say(Action::Rake(i), "Turn the beans"),
                _ => None,
            }
        }
        SpotKind::Roast if has(Form::Green) => say(Action::Roast, "Roast beans"),
        SpotKind::Brew if play.cup.is_none() && play.pantry.count(|f| matches!(f, Form::Roasted(_))) > 0 => say(Action::Brew, "Make a coffee"),
        SpotKind::Sign => say(Action::Sign, if play.open { "Close the cafe" } else { "Open the cafe" }),
        SpotKind::Market => say(Action::Market, "Shop at the market"),
        SpotKind::Home => say(Action::Sleep, "Go to bed"),
        SpotKind::Cat => say(Action::Pet, "Pet the cat"),
        _ => None,
    }
}

fn offer(
    map: Res<Map>,
    play: Res<Play>,
    keys: Res<ButtonInput<KeyCode>>,
    player: Single<&Player>,
    guests: Query<(Entity, &Guest)>,
    mut seed: ResMut<Seed>,
    mut offer: ResMut<Offer>,
) {
    if keys.just_pressed(KeyCode::KeyQ) {
        let from = Variety::ALL.iter().position(|&v| v == seed.0).unwrap_or(0);
        if let Some(next) = (1..=3).map(|k| Variety::ALL[(from + k) % 3]).find(|&v| play.seeds(v) > 0) {
            seed.0 = next;
        }
    }
    let ahead = player.at + [Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X, Vec2::X][player.facing as usize] * 6.0;
    let mut best = REACH;
    *offer = Offer::default();
    for spot in &map.spots {
        let distance = ahead.distance(spot.stand()).min(player.at.distance(spot.stand()));
        if distance < best
            && let Some((action, label)) = chore(&play, &mut seed, spot.kind, spot.index)
        {
            best = distance;
            *offer = Offer { action: Some(action), label, at: spot.at() };
        }
    }
    for (entity, guest) in &guests {
        // The counter is between you and the queue, so guests can be reached from further away.
        let reach = if matches!(guest.phase, Phase::Ordering) { 3.0 } else { 1.15 };
        let distance = player.at.distance(guest.at) / reach;
        if distance < best
            && let Some((request, label)) = guest.request(&play)
        {
            best = distance;
            *offer = Offer { action: Some(Action::Guest(entity, request)), label, at: guest.at - Vec2::Y * 8.0 };
        }
    }
}

fn point(mode: Res<State<Mode>>, offer: Res<Offer>, marker: Single<(&mut Transform, &mut Visibility), With<Marker>>) {
    let (mut transform, mut visibility) = marker.into_inner();
    let shown = offer.action.is_some() && *mode == Mode::World && !matches!(offer.action, Some(Action::Guest(..)));
    visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    transform.translation = place(offer.at) + Vec3::new(0.0, 34.0, BUBBLE_LAYER);
}

fn begin(keys: Res<ButtonInput<KeyCode>>, offer: Res<Offer>, mut swing: ResMut<Swing>, mut player: Single<&mut Player>) {
    let Some(action) = offer.action.filter(|_| swing.0.is_none()) else { return };
    if !(keys.just_pressed(KeyCode::KeyE) || (keys.pressed(KeyCode::KeyE) && action.repeats())) {
        return;
    }
    if action.effort() > 0.0 {
        player.busy = action.effort();
        let towards = offer.at - Vec2::Y * 4.0 - player.at;
        if towards.length() > 7.0 {
            player.facing = Facing::towards(towards);
        }
    }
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
            fx.puff(Puff::Soil, at, 2.0, 12);
            fx.puff(Puff::Leaf, at, 6.0, 4);
            bounce(&mut fx, Shows::Bush(i));
        }
        Action::Water(i) => {
            for wet in play.water(i) {
                let offset = (wet as f32 - i as f32) * 64.0;
                fx.puff(Puff::Water, at + Vec2::new(offset, -2.0), 22.0, 14);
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
                fx.puff(Puff::Bean, at, 18.0, 22);
                bounce(&mut fx, Shows::Bed(i));
            }
        }
        Action::Rake(i) => {
            play.beds[i].turn();
            for dx in [-22.0, 0.0, 22.0] {
                fx.puff(Puff::Bean, at + Vec2::X * dx, 18.0, 7);
            }
            bounce(&mut fx, Shows::Bed(i));
            fx.text(at, "Turned!", gold);
        }
        Action::Collect(i) => {
            if let Some(beans) = play.collect(i) {
                fx.puff(Puff::Bean, at, 18.0, 16);
                bounce(&mut fx, Shows::Bed(i));
                fx.text(at, format!("+{} {}", beans.amount, beans.name()), gold);
            }
        }
        Action::Sign => {
            play.open = !play.open;
            bounce(&mut fx, Shows::Sign);
            fx.puff(Puff::Spark, at, 20.0, if play.open { 18 } else { 4 });
            fx.text(at, if play.open { "Open!" } else { "Closed" }, gold);
            if play.open {
                player.cheer = 0.9;
            }
        }
        Action::Pet => {
            for _ in 0..3 {
                fx.icon(at, "heart");
            }
            let purr = ["Prrrr.", "Mrrp?", "The cat allows it.", "Prrrrrrr."][fx.dice.0.index(4)];
            fx.text(at, purr, gold);
        }
        Action::Wash => next.set(Mode::Wash),
        Action::Roast => next.set(Mode::Roast),
        Action::Brew => next.set(Mode::Brew),
        Action::Market => next.set(Mode::Market),
        Action::Sleep => next.set(Mode::Night),
        Action::Guest(entity, request) => _ = requests.write(Asked(entity, request)),
    }
}

/// The player turned to a guest.
#[derive(Message)]
pub struct Asked(pub Entity, pub Request);
