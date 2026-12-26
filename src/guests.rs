//! Everybody who comes for coffee. The computer of the host decides what they do, all others show it.

use bevy::prelude::*;
use coffee_text::tr;
use coffee_sim::{
    guests::{Mood, Taste, VILLAGERS, Villager, Visitor},
    recipes::Recipe,
    skills::Perk,
};
use serde::{Deserialize, Serialize};

use crate::{
    Mode, Play,
    anim::{Animation, Sheets},
    bedtime::Morning,
    fx::{Dice, Fx, Puff, Scenery},
    interact::Asked,
    player::{Facing, Player},
    save::Opened,
    talk::{Face, Talk},
    together::{Happened, Happening, Party, governs, is_alive},
    ui::roast_icon,
    weather::Air,
    world::{BUBBLE_LAYER, Map, SpotKind, place},
};

const PACE: f32 = 60.0;
const DRINK_SECONDS: f32 = 13.0;
/// After this long nobody is cross, but they do have other plans.
const PATIENCE_SECONDS: f32 = 170.0;
/// Guests at the same time. A lovely cafe draws more.
const FEWEST_GUESTS: usize = 4;
const CHARM_PER_GUEST: f32 = 25.0;
const VISITOR_SHEETS: [&str; 8] = ["visitor0", "visitor1", "visitor2", "visitor3", "visitor4", "visitor5", "visitor6", "visitor7"];
/// Villagers in the order of the portrait sheet. The vendor and the visitors follow.
const FACES: [&str; 6] = ["marlo", "wren", "ilse", "tobi", "pia", "juno"];

/// A guest of another computer may be this far from where it should be.
const DRIFT: f32 = 10.0;

#[derive(Serialize, Deserialize, Clone)]
pub enum Who {
    Villager(#[serde(with = "neighbour")] &'static Villager),
    Visitor(Visitor),
}

mod neighbour {
    use super::{VILLAGERS, Villager};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};

    pub fn serialize<S: Serializer>(who: &Villager, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(who.id)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<&'static Villager, D::Error> {
        let id = String::deserialize(from)?;
        VILLAGERS.iter().find(|v| v.id == id).ok_or_else(|| D::Error::custom("nobody has this name"))
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// Walking to the counter.
    Arriving,
    /// At the counter, nobody asked yet.
    Ordering,
    /// Walking to a seat.
    Settling,
    Waiting,
    Drinking(f32),
    Leaving,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Request {
    TakeOrder,
    Serve,
    Chat,
}

#[derive(Component, Serialize, Deserialize, Clone)]
pub struct Guest {
    id: u32,
    pub who: Who,
    taste: Taste,
    pub phase: Phase,
    pub at: Vec2,
    pub waited: f32,
    pub path: Vec<Vec2>,
    queue: usize,
    pub seat: Vec2,
    /// With the player of this computer.
    #[serde(skip)]
    chatted: bool,
    #[serde(skip)]
    delight: f32,
    /// What they were seen doing last.
    #[serde(skip)]
    seen: Option<Phase>,
}

/// Everybody who is there, as the host sees it.
#[derive(Message)]
pub struct Present(pub Vec<Guest>);

/// Somebody may take an order or serve. Only the first who asks may.
#[derive(Message, Serialize, Deserialize, Clone, Copy)]
pub struct Granted {
    pub guest: u32,
    pub request: Request,
}

#[derive(Component)]
struct Bubble;

/// The hour at which the next guest sets out, and how many there have been.
#[derive(Resource, Default)]
struct NextGuest(f32, u32);

impl Guest {
    pub fn name(&self) -> &'static str {
        match &self.who {
            Who::Villager(v) => v.name(),
            Who::Visitor(v) => v.name(),
        }
    }

    pub fn taste(&self) -> &Taste {
        &self.taste
    }

    pub fn face(&self) -> usize {
        match &self.who {
            Who::Villager(v) => FACES.iter().position(|id| *id == v.id).unwrap_or(0),
            Who::Visitor(v) => FACES.len() + 1 + v.look,
        }
    }

    fn villager(&self) -> Option<&'static Villager> {
        match self.who {
            Who::Villager(v) => Some(v),
            Who::Visitor(_) => None,
        }
    }

    pub fn needs_seat(&self) -> bool {
        self.phase != Phase::Leaving
    }

    pub fn has_ordered(&self) -> bool {
        matches!(self.phase, Phase::Settling | Phase::Waiting)
    }

    /// What others have to know at once.
    pub fn state(&self) -> (u32, std::mem::Discriminant<Phase>) {
        (self.id, std::mem::discriminant(&self.phase))
    }

    /// Lets somebody take the order or serve, if nobody else already did.
    pub fn grant(&mut self, map: &Map, Granted { guest, request }: Granted) -> bool {
        match (request, self.phase) {
            _ if guest != self.id => return false,
            (Request::TakeOrder, Phase::Ordering) => {
                self.phase = Phase::Settling;
                self.path = map.path(self.at, self.seat);
            }
            (Request::Serve, Phase::Waiting) => self.phase = Phase::Drinking(DRINK_SECONDS),
            _ => return false,
        }
        true
    }

    fn leave(&mut self, map: &Map) {
        self.phase = Phase::Leaving;
        self.path = map.path(self.at, map.spot(SpotKind::Entrance, 0).at());
    }

    pub fn request(&self, play: &Play) -> Option<(Request, String)> {
        let name = self.name();
        match self.phase {
            Phase::Ordering => Some((Request::TakeOrder, tr!("ask-order", name = name))),
            Phase::Waiting if play.cup.is_some() => Some((Request::Serve, tr!("ask-serve", name = name))),
            Phase::Waiting | Phase::Drinking(_) if !self.chatted && play.cup.is_none() => Some((Request::Chat, tr!("ask-chat", name = name))),
            _ => None,
        }
    }

    fn line(&self, play: &Play, text: String) -> Talk {
        let (role, hearts) = match self.villager() {
            Some(v) => (v.role(), Some(play.hearts(v.id))),
            None => (tr!("passing-through"), None),
        };
        Talk { face: Face::Person(self.face()), name: self.name().into(), role: role.into(), hearts, page: None, text }
    }

    /// Hands over a recipe page.
    fn tell(&self, play: &Play, recipe: &'static Recipe) -> Talk {
        Talk { page: Some((recipe, play.pieces(recipe.drink))), ..self.line(play, recipe.told().into()) }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<NextGuest>()
        .add_message::<Asked>()
        .add_message::<Granted>()
        .add_message::<Present>()
        .add_systems(Update, (welcome.run_if(governs), meet, stroll.run_if(is_alive), decide.run_if(governs), notice, ask, answer, overhear).chain())
        .add_observer(|_: On<Morning>, commands: Commands, guests: Query<Entity, With<Guest>>, next: ResMut<NextGuest>| send_home(commands, guests, next))
        .add_observer(|_: On<Opened>, commands: Commands, guests: Query<Entity, With<Guest>>, next: ResMut<NextGuest>| send_home(commands, guests, next));
}

fn send_home(mut commands: Commands, guests: Query<Entity, With<Guest>>, mut next: ResMut<NextGuest>) {
    guests.iter().for_each(|guest| commands.entity(guest).despawn());
    next.0 = 0.0;
}

pub fn face_of(villager: &str) -> usize {
    FACES.iter().position(|id| *id == villager).unwrap_or(0)
}

fn welcome(
    mut commands: Commands,
    mut play: ResMut<Play>,
    map: Res<Map>,
    sheets: Res<Sheets>,
    mut dice: ResMut<Dice>,
    mut next: ResMut<NextGuest>,
    guests: Query<&Guest>,
) {
    let charm = play.charm();
    let most = FEWEST_GUESTS + (charm / CHARM_PER_GUEST) as usize;
    if !play.open || play.hour > play.last_order() || play.hour < next.0 || guests.iter().count() >= most {
        return;
    }
    let staying = || guests.iter().filter(|g| g.phase != Phase::Leaving);
    let Some(queue) = (0..3).find(|i| !staying().any(|g| g.queue == *i && matches!(g.phase, Phase::Arriving | Phase::Ordering))) else { return };
    let seats: Vec<Vec2> = map.seats.iter().copied().filter(|seat| !staying().any(|g| g.seat == *seat)).collect();
    if seats.is_empty() {
        return;
    }
    let due = VILLAGERS.iter().find(|v| (v.hour..v.hour + 3.5).contains(&play.hour) && !play.visited.contains(v.id));
    let who = match due {
        Some(villager) => {
            play.visited.insert(villager.id.into());
            Who::Villager(villager)
        }
        None => Who::Visitor(Visitor::random(&mut dice.0, &play.cravings())),
    };
    next.1 += 1;
    next.0 = play.hour + dice.0.range(0.35, 0.8) * play.reluctance() * (1.0 - charm.min(120.0) / 300.0) * if play.knows_how(Perk::SlowCoffee) { 2.0 } else { 1.0 };
    let at = map.spot(SpotKind::Entrance, 0).at();
    let taste = match &who {
        Who::Villager(v) if play.made.contains_key(&v.taste.other) && dice.0.unit() < 0.5 => Taste { drink: v.taste.other, ..v.taste },
        Who::Villager(v) => v.taste,
        Who::Visitor(v) => v.taste,
    };
    let guest = Guest {
        id: next.1,
        who,
        taste,
        phase: Phase::Arriving,
        at,
        waited: 0.0,
        path: map.path(at, map.spot(SpotKind::Queue, queue).at()),
        queue,
        seat: dice.0.choose(&seats),
        chatted: false,
        delight: 0.0,
        seen: None,
    };
    enter(&mut commands, &sheets, guest);
}

fn enter(commands: &mut Commands, sheets: &Sheets, guest: Guest) {
    let sheet = match &guest.who {
        Who::Villager(villager) => villager.id,
        Who::Visitor(visitor) => VISITOR_SHEETS[visitor.look % VISITOR_SHEETS.len()],
    };
    let at = Transform::from_translation(place(guest.at));
    commands.spawn((guest, sheets.looping(sheet, "idle"), at));
}

/// Takes over from the host who is there.
fn meet(mut commands: Commands, mut present: MessageReader<Present>, sheets: Res<Sheets>, mut guests: Query<(Entity, &mut Guest)>) {
    let Some(Present(now)) = present.read().last() else { return };
    for (entity, mut guest) in &mut guests {
        let Some(new) = now.iter().find(|new| new.id == guest.id) else {
            commands.entity(entity).despawn();
            continue;
        };
        let strays = guest.at.distance(new.at) > DRIFT;
        if strays || guest.state() != new.state() {
            guest.path.clone_from(&new.path);
        }
        if strays {
            guest.at = new.at;
        }
        (guest.phase, guest.waited, guest.seat, guest.queue) = (new.phase, new.waited, new.seat, new.queue);
    }
    for new in now.iter().filter(|new| guests.iter().all(|(_, guest)| guest.id != new.id)) {
        enter(&mut commands, &sheets, new.clone());
    }
}

/// Walks and sits, whoever decided it.
fn stroll(
    time: Res<Time>,
    air: Res<Air>,
    map: Res<Map>,
    mut guests: Query<(Entity, &mut Guest, &mut Transform, &mut Animation, Option<&Children>), Without<Player>>,
    bubbles: Query<(), With<Bubble>>,
    mut fx: Scenery,
) {
    let dt = time.delta_secs();
    for (entity, mut guest, mut transform, mut animation, children) in &mut guests {
        animation.speed = 1.0;
        if let Some(&to) = guest.path.first() {
            let hurry = guest.taste().hurry;
            let wet = if map.is_dry(guest.at) { 0.0 } else { air.sky.rain };
            let reach = PACE * (1.0 + 0.7 * hurry + 0.5 * wet) * dt;
            let delta = to - guest.at;
            if delta.length() <= reach {
                guest.at = to;
                guest.path.remove(0);
            } else {
                guest.at += delta.normalize() * reach;
            }
            if delta.length() > 1.0 {
                animation.play(Facing::towards(delta).of(["walk_down", "walk_up", "walk_left", "walk_right"]));
                animation.speed = 0.75 * (1.0 + 0.7 * hurry + 0.5 * wet);
            }
        } else {
            match guest.phase {
                Phase::Ordering => animation.play("idle_up"),
                Phase::Drinking(_) if guest.delight > 0.0 => animation.play("happy"),
                Phase::Waiting | Phase::Drinking(_) => animation.play("sit"),
                _ => {}
            }
        }
        guest.delight -= dt;
        transform.translation = place(guest.at);

        let wants_bubble = matches!(guest.phase, Phase::Ordering | Phase::Waiting);
        let shown: Vec<Entity> = children.map(|c| c.iter().filter(|&c| bubbles.contains(c)).collect()).unwrap_or_default();
        if wants_bubble && shown.is_empty() {
            let sheets = &fx.sheets;
            fx.commands.entity(entity).with_children(|parent| {
                let above = Transform::from_xyz(0.0, 40.0, BUBBLE_LAYER);
                if guest.phase == Phase::Ordering {
                    parent.spawn((Bubble, sheets.looping("bubble", "wait"), above));
                    return;
                }
                let taste = guest.taste();
                parent.spawn((Bubble, sheets.looping("bubble", "order"), above)).with_children(|bubble| {
                    let aside = if taste.drink.has_roast() { 8.0 } else { 0.0 };
                    bubble.spawn((sheets.tagged("icons", taste.drink.icon()), Transform::from_xyz(-aside, 17.0, 0.1)));
                    if taste.drink.has_roast() {
                        bubble.spawn((sheets.tagged("icons", &roast_icon(taste.roast)), Transform::from_xyz(aside, 17.0, 0.1)));
                    }
                });
            });
        } else if !wants_bubble {
            shown.into_iter().for_each(|bubble| fx.commands.entity(bubble).despawn());
        }
    }
}

/// What everybody does next.
fn decide(mut commands: Commands, time: Res<Time>, map: Res<Map>, mut guests: Query<(Entity, &mut Guest)>) {
    let dt = time.delta_secs();
    for (entity, mut guest) in &mut guests {
        let arrived = guest.path.is_empty();
        match guest.phase {
            Phase::Arriving if arrived => guest.phase = Phase::Ordering,
            Phase::Settling if arrived => guest.phase = Phase::Waiting,
            Phase::Leaving if arrived => commands.entity(entity).despawn(),
            Phase::Drinking(left) if left <= 0.0 => guest.leave(&map),
            Phase::Drinking(left) => guest.phase = Phase::Drinking(left - dt),
            Phase::Ordering | Phase::Waiting if guest.waited > PATIENCE_SECONDS => guest.leave(&map),
            Phase::Ordering | Phase::Waiting | Phase::Settling => guest.waited += dt,
            _ => {}
        }
    }
}

/// Hears the door, and whoever gives up.
fn notice(mut guests: Query<&mut Guest>, mut player: Single<&mut Player>, mut fx: Scenery) {
    for mut guest in &mut guests {
        let now = guest.phase;
        let before = guest.bypass_change_detection().seen.replace(now);
        if before.is_none() || before == Some(now) {
            continue;
        }
        match (before, guest.phase) {
            (Some(Phase::Arriving), Phase::Ordering) => {
                fx.sounds.play("doorbell");
                // Nobody should sleep through a guest.
                if player.rest.is_some_and(|rest| rest.flies) {
                    player.stand_up();
                }
            }
            (Some(Phase::Ordering | Phase::Waiting), Phase::Leaving) => fx.say(guest.at, tr!("no-seat")),
            _ => {}
        }
    }
}

/// Neighbours share a recipe once they like you, travellers when they feel like it.
fn told(guest: &Guest, play: &mut Play) -> Option<&'static Recipe> {
    match guest.villager() {
        Some(villager) => play.told_by_friend(villager.id),
        None => play.told_by_traveller(),
    }
}

fn ask(mut asked: MessageReader<Asked>, mut guests: Query<&mut Guest>, map: Res<Map>, mut party: ResMut<Party>, mut granted: MessageWriter<Granted>) {
    for &Asked(entity, request) in asked.read() {
        let Ok(mut guest) = guests.get_mut(entity) else { continue };
        let wish = Granted { guest: guest.id, request };
        if request != Request::Chat && party.is_visiting() {
            party.ask(wish);
        } else if request == Request::Chat || guest.grant(&map, wish) {
            granted.write(wish);
        }
    }
}

fn answer(
    mut granted: MessageReader<Granted>,
    mut guests: Query<&mut Guest>,
    mut play: ResMut<Play>,
    mut party: ResMut<Party>,
    mut next: ResMut<NextState<Mode>>,
    mut player: Single<&mut Player>,
    mut fx: Fx,
) {
    for Granted { guest, request } in granted.read() {
        let Some(mut guest) = guests.iter_mut().find(|g| g.id == *guest) else { continue };
        match request {
            Request::TakeOrder => {
                let text = match &guest.who {
                    Who::Villager(v) if guest.taste.drink != v.taste.drink => v.other_order().to_string(),
                    Who::Villager(v) => v.order(&mut fx.dice.0).to_string(),
                    Who::Visitor(v) => v.order(),
                };
                fx.commands.insert_resource(guest.line(&play, text));
                next.set(Mode::Talk);
            }
            Request::Chat if let Some(gift) = guest.villager().and_then(|v| play.gift_from(v.id)) => {
                fx.commands.insert_resource(guest.line(&play, gift.text().into()));
                fx.sounds.play("quest");
                next.set(Mode::Talk);
            }
            Request::Chat if let Some(recipe) = told(&guest, &mut play) => {
                fx.commands.insert_resource(guest.tell(&play, recipe));
                fx.sounds.play("paper_found");
                next.set(Mode::Talk);
                guest.chatted = true;
            }
            Request::Chat => {
                let points = guest.villager().map(|v| play.friendship.get(v.id).copied().unwrap_or(0));
                let weather = play.small_talk();
                let text = match &guest.who {
                    _ if weather.is_some() => weather.unwrap_or_default(),
                    Who::Villager(v) => v.line(points.unwrap_or(0), &mut fx.dice.0),
                    Who::Visitor(v) => v.talk(),
                };
                fx.commands.insert_resource(guest.line(&play, text.into()));
                next.set(Mode::Talk);
                guest.chatted = true;
                if let Some(v) = guest.villager() {
                    play.befriend(v.id, 3);
                    fx.icon(guest.at, "heart");
                }
            }
            Request::Serve => {
                let cold = play.cup.as_ref().is_some_and(|cup| cup.freshness() < 0.4);
                let Some((verdict, vessel)) = play.serve(guest.taste(), guest.waited, guest.villager().map(|v| v.id)) else { continue };
                fx.sounds.play("coin");
                fx.sounds.play("sip");
                if let Some(vessel) = vessel {
                    let sprite = fx.sheets.still("wares", vessel.frame());
                    fx.lift(guest.at + Vec2::X * 12.0, sprite);
                }
                react(&mut fx, &mut guest, verdict.mood, cold);
                party.tell(Happening::Served { guest: guest.id, mood: verdict.mood, cold });
                let tip = if verdict.tip > 0 { tr!("tip", coins = verdict.tip) } else { String::new() };
                fx.gain(player.at, "coin", format!("{}  {tip}", verdict.price).trim_end());
                fx.puff(Puff::Steam, guest.at, 26.0, if cold { 0 } else { 5 });
                if verdict.mood > Mood::Polite {
                    fx.puff(Puff::Spark, player.at, 26.0, 14);
                    player.cheer = 0.8;
                }
                if verdict.mood == Mood::Delighted {
                    fx.sounds.play("success");
                    (0..4).for_each(|_| fx.icon(guest.at, "heart"));
                }
            }
        }
    }
}

fn react<const MINE: bool>(fx: &mut Fx<MINE>, guest: &mut Guest, mood: Mood, cold: bool) {
    let reaction = match &guest.who {
        _ if cold => tr!("cold-coffee"),
        Who::Villager(v) => v.reaction(mood),
        Who::Visitor(v) => v.reaction(mood),
    };
    fx.say(guest.at, reaction);
    if mood == Mood::Delighted {
        guest.delight = 1.6;
    }
}

/// What guests say to somebody else who serves them.
fn overhear(mut happened: MessageReader<Happened>, mut guests: Query<&mut Guest>, mut fx: Scenery) {
    for Happened(_, happening) in happened.read() {
        if let Happening::Served { guest, mood, cold } = happening
            && let Some(mut guest) = guests.iter_mut().find(|g| g.id == *guest)
        {
            react(&mut fx, &mut guest, *mood, *cold);
        }
    }
}
