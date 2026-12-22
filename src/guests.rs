use bevy::{platform::collections::HashSet, prelude::*};
use coffee_sim::guests::{Drink, Mood, Taste, VILLAGERS, Villager, Visitor, judge};

use crate::{
    Mode, Play,
    anim::{Animation, Sheets},
    fx::{Dice, Fx, Puff},
    interact::Asked,
    player::{Facing, Player},
    talk::Talk,
    ui::{GOLD, roast_icon},
    world::{BUBBLE_LAYER, Map, SpotKind, place},
};

const PACE: f32 = 48.0;
const DRINK_SECONDS: f32 = 13.0;
/// After this long nobody is cross, but they do have other plans.
const PATIENCE_SECONDS: f32 = 170.0;
const MOST_GUESTS: usize = 5;
const LAST_ORDER: f32 = 18.5;
const VISITOR_SHEETS: [&str; 8] = ["visitor0", "visitor1", "visitor2", "visitor3", "visitor4", "visitor5", "visitor6", "visitor7"];
/// Villagers in the order of the portrait sheet. The vendor and the visitors follow.
const FACES: [&str; 6] = ["marlo", "wren", "ilse", "tobi", "pia", "juno"];

pub enum Who {
    Villager(&'static Villager),
    Visitor(Visitor),
}

#[derive(Clone, Copy, PartialEq, Debug)]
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

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Request {
    TakeOrder,
    Serve,
    Chat,
}

#[derive(Component)]
pub struct Guest {
    pub who: Who,
    pub phase: Phase,
    pub at: Vec2,
    pub waited: f32,
    pub path: Vec<Vec2>,
    queue: usize,
    seat: usize,
    chatted: bool,
    delight: f32,
}

#[derive(Component)]
struct Bubble;

/// Who still comes today.
#[derive(Resource, Default)]
struct Door {
    came: HashSet<&'static str>,
    next: f32,
}

impl Guest {
    pub fn name(&self) -> &'static str {
        match &self.who {
            Who::Villager(v) => v.name,
            Who::Visitor(v) => v.name,
        }
    }

    pub fn taste(&self) -> &Taste {
        match &self.who {
            Who::Villager(v) => &v.taste,
            Who::Visitor(v) => &v.taste,
        }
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

    pub fn has_ordered(&self) -> bool {
        matches!(self.phase, Phase::Settling | Phase::Waiting)
    }

    pub fn request(&self, play: &Play) -> Option<(Request, String)> {
        let name = self.name();
        match self.phase {
            Phase::Ordering => Some((Request::TakeOrder, format!("Take {name}'s order"))),
            Phase::Waiting if play.cup.is_some() => Some((Request::Serve, format!("Serve {name}"))),
            Phase::Waiting | Phase::Drinking(_) if !self.chatted && play.cup.is_none() => Some((Request::Chat, format!("Chat with {name}"))),
            _ => None,
        }
    }

    fn line(&self, play: &Play, text: String) -> Talk {
        let (role, hearts) = match self.villager() {
            Some(v) => (v.role, Some(Villager::friendship_level(play.friendship.get(v.id).copied().unwrap_or(0)))),
            None => ("passing through", None),
        };
        Talk { face: self.face(), name: self.name(), role, hearts, text }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Door>()
        .add_message::<Asked>()
        .add_systems(Update, (welcome, stroll, answer).chain().run_if(in_state(Mode::World)))
        .add_systems(OnExit(Mode::Night), |mut commands: Commands, guests: Query<Entity, With<Guest>>, mut door: ResMut<Door>| {
            guests.iter().for_each(|guest| commands.entity(guest).despawn());
            *door = Door::default();
        });
}

fn welcome(mut commands: Commands, play: Res<Play>, map: Res<Map>, sheets: Res<Sheets>, mut dice: ResMut<Dice>, mut door: ResMut<Door>, guests: Query<&Guest>) {
    if !play.open || play.hour > LAST_ORDER || play.hour < door.next || guests.iter().count() >= MOST_GUESTS {
        return;
    }
    let staying = || guests.iter().filter(|g| g.phase != Phase::Leaving);
    let Some(queue) = (0..3).find(|i| !staying().any(|g| g.queue == *i && matches!(g.phase, Phase::Arriving | Phase::Ordering))) else { return };
    let seats: Vec<usize> = (0..8).filter(|i| !staying().any(|g| g.seat == *i)).collect();
    if seats.is_empty() {
        return;
    }
    let due = VILLAGERS.iter().find(|v| (v.hour..v.hour + 3.5).contains(&play.hour) && !door.came.contains(v.id));
    let (who, sheet) = match due {
        Some(villager) => {
            door.came.insert(villager.id);
            (Who::Villager(villager), villager.id)
        }
        None => {
            let visitor = Visitor::random(&mut dice.0);
            let sheet = VISITOR_SHEETS[visitor.look];
            (Who::Visitor(visitor), sheet)
        }
    };
    door.next = play.hour + dice.0.range(0.3, 0.75);
    let at = map.spot(SpotKind::Entrance, 0).at();
    let guest = Guest {
        who,
        phase: Phase::Arriving,
        at,
        waited: 0.0,
        path: map.path(at, map.spot(SpotKind::Queue, queue).at()),
        queue,
        seat: dice.0.choose(&seats),
        chatted: false,
        delight: 0.0,
    };
    commands.spawn((guest, sheets.looping(sheet, "idle"), Transform::from_translation(place(at))));
}

fn stroll(
    time: Res<Time>,
    map: Res<Map>,
    mut guests: Query<(Entity, &mut Guest, &mut Transform, &mut Animation, Option<&Children>)>,
    bubbles: Query<(), With<Bubble>>,
    mut fx: Fx,
) {
    let dt = time.delta_secs();
    for (entity, mut guest, mut transform, mut animation, children) in &mut guests {
        let mut arrived = false;
        if let Some(&to) = guest.path.first() {
            let hurry = guest.taste().hurry;
            let reach = PACE * (1.0 + 0.7 * hurry) * dt;
            let delta = to - guest.at;
            if delta.length() <= reach {
                guest.at = to;
                guest.path.remove(0);
                arrived = guest.path.is_empty();
            } else {
                guest.at += delta.normalize() * reach;
            }
            if delta.length() > 1.0 {
                animation.play(Facing::towards(delta).of(["walk_down", "walk_up", "walk_left", "walk_right"]));
                animation.speed = 0.75 * (1.0 + 0.7 * hurry);
            }
        }
        if arrived {
            guest.phase = match guest.phase {
                Phase::Arriving => Phase::Ordering,
                Phase::Settling => Phase::Waiting,
                Phase::Leaving => {
                    fx.commands.entity(entity).despawn();
                    continue;
                }
                other => other,
            };
            animation.speed = 1.0;
        }
        guest.delight -= dt;
        match guest.phase {
            Phase::Ordering => {
                guest.waited += dt;
                animation.play("idle_up");
            }
            Phase::Waiting => {
                guest.waited += dt;
                animation.play("sit");
            }
            Phase::Settling => guest.waited += dt,
            Phase::Drinking(left) => {
                animation.play(if guest.delight > 0.0 { "happy" } else { "sit" });
                guest.phase = Phase::Drinking(left - dt);
                if left <= 0.0 {
                    guest.phase = Phase::Leaving;
                    guest.path = map.path(guest.at, map.spot(SpotKind::Entrance, 0).at());
                }
            }
            _ => {}
        }
        if guest.waited > PATIENCE_SECONDS && matches!(guest.phase, Phase::Ordering | Phase::Waiting) {
            fx.say(guest.at, "I'll come back another day!");
            guest.phase = Phase::Leaving;
            guest.path = map.path(guest.at, map.spot(SpotKind::Entrance, 0).at());
        }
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
                let drink = if taste.drink == Drink::Latte { "latte" } else { "espresso" };
                parent.spawn((Bubble, sheets.looping("bubble", "order"), above)).with_children(|bubble| {
                    bubble.spawn((sheets.tagged("icons", drink), Transform::from_xyz(-8.0, 17.0, 0.1)));
                    bubble.spawn((sheets.tagged("icons", &roast_icon(taste.roast)), Transform::from_xyz(8.0, 17.0, 0.1)));
                });
            });
        } else if !wants_bubble {
            shown.into_iter().for_each(|bubble| fx.commands.entity(bubble).despawn());
        }
    }
}

fn answer(
    mut asked: MessageReader<Asked>,
    mut guests: Query<&mut Guest>,
    mut play: ResMut<Play>,
    map: Res<Map>,
    mut next: ResMut<NextState<Mode>>,
    mut player: Single<&mut Player>,
    mut fx: Fx,
) {
    for Asked(entity, request) in asked.read() {
        let Ok(mut guest) = guests.get_mut(*entity) else { continue };
        match request {
            Request::TakeOrder => {
                let text = match &guest.who {
                    Who::Villager(v) => fx.dice.0.choose(&v.order).to_string(),
                    Who::Visitor(v) => v.order(),
                };
                fx.commands.insert_resource(guest.line(&play, text));
                next.set(Mode::Talk);
                guest.phase = Phase::Settling;
                guest.path = map.path(guest.at, map.spot(SpotKind::Seat, guest.seat).at());
            }
            Request::Chat => {
                let points = guest.villager().map(|v| play.friendship.get(v.id).copied().unwrap_or(0));
                let text = match &guest.who {
                    Who::Villager(v) => v.line(points.unwrap_or(0), &mut fx.dice.0),
                    Who::Visitor(v) => v.talk(),
                };
                fx.commands.insert_resource(guest.line(&play, text.into()));
                next.set(Mode::Talk);
                guest.chatted = true;
                if let Some(v) = guest.villager() {
                    *play.friendship.entry(v.id.into()).or_default() += 3;
                    fx.icon(guest.at, "heart");
                }
            }
            Request::Serve => {
                let Some(cup) = play.cup.take() else { continue };
                let verdict = judge(&cup, guest.taste(), guest.waited);
                play.paid(&verdict, guest.villager().map(|v| v.id));
                let reaction = match &guest.who {
                    Who::Villager(v) => v.reactions[verdict.mood as usize],
                    Who::Visitor(v) => v.reaction(verdict.mood),
                };
                fx.say(guest.at, reaction);
                let tip = if verdict.tip > 0 { format!("  +{} tip", verdict.tip) } else { String::new() };
                fx.text(player.at, format!("+{}{tip}", verdict.price), GOLD);
                fx.icon(player.at, "coin");
                fx.puff(Puff::Steam, guest.at, 26.0, 5);
                if verdict.mood > Mood::Polite {
                    fx.puff(Puff::Spark, player.at, 26.0, 14);
                    player.cheer = 0.8;
                }
                if verdict.mood == Mood::Delighted {
                    guest.delight = 1.6;
                    (0..4).for_each(|_| fx.icon(guest.at, "heart"));
                }
                guest.phase = Phase::Drinking(DRINK_SECONDS);
            }
        }
    }
}
