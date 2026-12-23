//! What E does, depending on where you stand.

use bevy::prelude::*;
use coffee_sim::{
    beans::{Form, Variety},
    decor::GROUNDS,
    farm::Bed,
    game::BEDTIME,
    material::Material,
    skills::Which,
};

use crate::{
    Mode, Play,
    anim::Sheets,
    belts::Rolling,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    games::Job,
    guests::{Guest, Phase, Request},
    player::{Facing, Player},
    talk::{Face, Talk},
    tools::Tools,
    ui::{bean_icon, seed_icon},
    world::{BUBBLE_LAYER, Map, Shows, Spot, SpotKind, place},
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
    Lanterns,
    Fell(usize),
    OpenRock(usize),
    Bathe,
    /// Learning at the six stones.
    Learn,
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
            Self::Gather(..) | Self::Search(_) => 0.4,
            Self::LightKiln | Self::OpenKiln => 0.3,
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
pub struct Swing(Option<(Action, Vec2, f32)>);

#[derive(Component)]
struct Marker;

pub fn plugin(app: &mut App) {
    app.init_resource::<Offer>()
        .init_resource::<Swing>()
        .insert_resource(Seed(Variety::Valley))
        .add_systems(PostStartup, |mut commands: Commands, sheets: Res<Sheets>| _ = commands.spawn((Marker, sheets.looping("marker", "bob"), Transform::default())))
        .add_systems(Update, (offer, begin, finish, explain, shortcuts).chain().run_if(in_state(Mode::World)))
        .add_systems(Update, point);
}

fn chore(play: &Play, seed: &mut Seed, spot: &Spot) -> Option<(Action, String)> {
    let i = spot.index;
    let has = |form: Form| play.pantry.count(|f| f == form) > 0;
    let say = |action, text: &str| Some((action, text.to_string()));
    match spot.kind {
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
        SpotKind::Brew if play.cup.is_none() => say(Action::Brew, "Make coffee"),
        SpotKind::Page if play.is_hidden(i) => say(Action::Search(i), "Reach into the bush"),
        SpotKind::Sign => say(Action::Sign, if play.open { "Close the cafe" } else { "Open the cafe" }),
        SpotKind::Market => say(Action::Market, "Shop at the market"),
        SpotKind::Home if play.can_sleep() => say(Action::Sleep, "Go to bed"),
        SpotKind::Home => say(Action::TooEarly, "Go to bed"),
        SpotKind::Forage => {
            let item = spot.item.filter(|&item| play.is_lying_there(i, item))?;
            let verb = if matches!(item, Material::Clay | Material::Kaolin) { "Dig up" } else { "Pick up" };
            Some((Action::Gather(i, item), format!("{verb} {}", item.name().to_lowercase())))
        }
        SpotKind::Wheel => say(Action::Throw, "Make a cup"),
        SpotKind::Kiln if play.kiln.is_finished() => say(Action::OpenKiln, "Open the kiln"),
        SpotKind::Kiln if !play.kiln.pots.is_empty() && play.kiln.hours_left.is_none() => say(Action::LightKiln, "Light the kiln (2 wood)"),
        SpotKind::Workbench => say(Action::Build, "Build furniture"),
        SpotKind::Board => say(Action::Board, "Read the notice board"),
        SpotKind::Bench => say(Action::Rest, "Sit down and let time pass"),
        SpotKind::Stones if play.can_light_lanterns() && play.hour >= 18.0 => say(Action::Lanterns, "Call the lanterns"),
        SpotKind::Stones => say(Action::Learn, "Listen to the stones"),
        SpotKind::Tree if play.cup.is_none() && play.can_fell(i) => say(Action::Fell(i), "Hold, and let go on the glint"),
        SpotKind::Rock if play.cup.is_none() && play.can_open(i) => say(Action::OpenRock(i), "Hold, and let go on the glint"),
        SpotKind::Spring => say(Action::Bathe, "Slip into the hot spring"),
        SpotKind::Cat => say(Action::Pet, "Pet the cat"),
        _ => None,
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
    rolling: Res<Rolling>,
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
    if player.resting {
        offer.action = Some(Action::Rest);
        offer.label = "Get up".into();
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
    let shown = offer.action.is_some() && *mode == Mode::World && !matches!(offer.action, Some(Action::Guest(..) | Action::Rest | Action::Fell(_) | Action::OpenRock(_)));
    visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    transform.translation = place(offer.at) + Vec3::new(0.0, 34.0, BUBBLE_LAYER);
}

fn begin(controls: Res<Controls>, offer: Res<Offer>, mut swing: ResMut<Swing>, mut player: Single<&mut Player>) {
    // Axe and pickaxe follow the button, see tools.rs.
    let Some(action) = offer.action.filter(|a| swing.0.is_none() && !matches!(a, Action::Fell(_) | Action::OpenRock(_))) else { return };
    if !(controls.just_pressed(Control::Use) || (controls.pressed(Control::Use) && action.repeats())) {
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
            fx.icon(at, item.id());
            fx.text(at, format!("+{amount} {}", item.name().to_lowercase()), gold);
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
            for (n, pot) in play.open_kiln().into_iter().enumerate() {
                let sprite = fx.sheets.still("wares", pot.frame());
                fx.lift(at + Vec2::X * (n as f32 * 14.0 - 34.0), sprite);
            }
            fx.text(at, "On your cafe's shelf!", gold);
        }
        Action::Build => next.set(Mode::Carpenter),
        Action::Board => next.set(Mode::Board),
        Action::Rest => {
            fx.sounds.play("sit");
            if player.resting {
                player.stand_up();
            } else {
                player.sit(at);
            }
        }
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
            player.sit(at);
        }
        Action::Learn => next.set(Mode::Skills),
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
    let finds = Material::ALL.into_iter().filter(|&m| play.materials(m) > 0).map(|m| (m.id(), m.id().to_string(), m.name(), match m {
        Material::Copper => format!("{} Stand at the mill or at the patio and press R to roll one out. It lies where you walk.", m.about()),
        _ => m.about().to_string(),
    }));
    let cup = play.cupboard.first().map(|_| ("cup", "vase".to_string(), "Handmade cups", "They wait on the wall of your cafe. Guests get the one that suits their drink best, enjoy it more and pay more. You can also sell cups at the market.".to_string()));
    let stored = play.storage.first().map(|_| ("furniture", "hammer".to_string(), "A piece of furniture", "It is in your store room. Stand at your cafe and press B to put it up, move things around or change their colour.".to_string()));
    let seed = play.seeds.iter().find(|(id, n)| **id > 0 && **n > 0).map(|(id, _)| ("seed", seed_icon(Variety::ALL[*id as usize]), "A new kind of seed", "Plant it on a free plot in the field and water it every day. Q switches between your seeds.".to_string()));
    let grown = Which::all().any(|w| play.skills.points(w) > 0).then(|| ("points", "wish".to_string(), "Something has grown", format!("Everything you do teaches you something. Press K to look at your trees and let a bud grow. There is a small tree for every craft, and a great one for everything together. The great one only listens at the six stones, {} of your cafe.", way(SpotKind::Stones))));
    let Some((id, icon, name, text)) = beans.chain(finds).chain(cup).chain(stored).chain(seed).chain(grown).find(|(id, ..)| !play.knows(id)) else { return };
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
