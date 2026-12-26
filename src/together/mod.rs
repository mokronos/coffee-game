//! Playing together. One player opens their valley and is its host: that computer decides what happens there and keeps the save.
//! Everybody else visits. They do things at once and tell the host, who may refuse (see `share.rs` in the sim).

pub mod buddy;
pub mod echo;
pub mod joys;
pub mod lobby;

use std::{
    collections::{BTreeMap, HashMap},
    time::{SystemTime, UNIX_EPOCH},
};

use bevy::{platform::collections::HashSet, prelude::*};
use coffee_net::{CLOSED, Event as Call, Id, Line, Net};
use coffee_sim::{
    game::{Game, Today},
    guests::{Coffee, Mood},
    look::Look,
    material::Material,
    matter::Change,
    share::{Common, News as Fresh, Own, Ruling, Sent, Visit},
    story::Wish,
    swing::{Block, Side},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{
    Mode, Play,
    anim::{Animation, Sheets},
    guests::{Granted, Guest, Present},
    player::{Focus, Player, doorstep},
    save::{self, Opened, Saves},
    settings::{Friend, Settings},
    tools::Job,
    world::Map,
};
use buddy::{Pose, Track};
use echo::Echo;
use joys::Joy;
use lobby::Tidings;

pub const SEATS: usize = 4;
/// The seat of whoever opened the valley.
const HOST: u8 = 0;
const RULES: &str = env!("RULES");

/// Why somebody hangs up, next to `CLOSED`.
const BYE: u32 = 1;
const OLD: u32 = 2;
const FULL: u32 = 3;
const NO: u32 = 4;

/// Seconds between two pictures of a player, two looks at the valley, two looks at the guests, and between keeping what visitors have.
const GLIMPSE: f32 = 0.05;
const TELL: f32 = 0.1;
const CROWD: f32 = 0.5;
const KEEP: f32 = 2.0;
/// Until the next try to get back into the valley.
const AGAIN: f32 = 1.0;
/// Between two looks at whether friends are there.
const GLANCE: f32 = 6.0;

/// Something that happens in the valley and does not follow from what is in it.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Happening {
    Echoes { at: (f32, f32), echoes: Vec<Echo> },
    Struck { job: Job, block: Block, from: Side, bounced: bool },
    Felled { tree: usize, way: f32 },
    Thrown { id: u32, from: (f32, f32) },
    /// What fire and water did: to which thing, where, and what.
    Changed(Vec<(u32, (f32, f32), Change)>),
    Picked { what: Material, from: (f32, f32) },
    Lantern(usize),
    Chat(String),
    /// A cup for the player at this seat.
    Hand(u8, Coffee),
    /// A hug, a high five or a toast with the player at this seat, who stands on the left or on the right.
    Joy { with: u8, joy: Joy, at: (f32, f32), left: bool },
    /// A hand is up and waits for another one.
    Raised,
    InBed(bool),
    Served { guest: u32, mood: Mood, cold: bool },
    /// The night is over, and what the day before was like.
    Dawn { day: u32, today: Today },
    Festival,
    Wish(Wish),
}

/// Somebody else did something.
#[derive(Message)]
pub struct Happened(pub u8, pub Happening);

/// From a visitor to the host.
#[derive(Serialize, Deserialize)]
enum Up {
    Hello { rules: String, name: String, look: Look, again: Option<u64> },
    Deed(Sent),
    Keep { own: Own, at: (f32, f32), refusals: u32 },
    Ask(Granted),
    Tell(Happening),
}

#[derive(Serialize, Deserialize)]
struct Welcome {
    seat: u8,
    session: u64,
    /// The visitor was here a moment ago, and goes on with what they have.
    resumes: bool,
    fresh: bool,
    ruling: Ruling,
    common: Common,
    own: Own,
    at: Option<(f32, f32)>,
}

/// From the host to a visitor.
#[derive(Serialize, Deserialize)]
enum Down {
    /// The host is being asked.
    Wait { name: String },
    Welcome(Box<Welcome>),
    Valley(Ruling, Fresh),
    Players(Vec<(u8, String, Look)>),
    Crowd(Vec<Guest>),
    Granted(Granted),
    From(u8, Happening),
}

/// What a valley says about itself to whoever looks.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Greeting {
    rules: String,
    pub name: String,
    pub day: u32,
    pub players: u8,
}

impl Greeting {
    pub fn is_playable(&self) -> bool {
        self.rules == RULES
    }
}

pub struct Mate {
    pub name: String,
    pub look: Look,
    pub track: Track,
    in_bed: bool,
}

impl Mate {
    fn new(name: String, look: Look) -> Self {
        Self { name, look, track: Track::default(), in_bed: false }
    }

    pub fn at(&self) -> Option<Vec2> {
        self.track.last().map(|pose| pose.at.into())
    }

    /// Stands somewhere on dry land and is not busy.
    pub fn is_free(&self) -> bool {
        self.track.last().is_some_and(|pose| pose.out && pose.sunk == 0 && !pose.dozes) && !self.in_bed
    }

    pub fn carries(&self) -> bool {
        self.track.last().is_some_and(|pose| pose.carries)
    }

    pub fn is_in_bed(&self) -> bool {
        self.in_bed
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// Has not said who they are.
    New,
    Knocking,
    In,
}

/// A line to a visitor.
struct Caller {
    id: Id,
    name: String,
    look: Look,
    seat: u8,
    stage: Stage,
    ruling: Ruling,
    /// The last ruling they heard of.
    told: Ruling,
    glimpse: u32,
    again: Option<u64>,
}

struct Host {
    session: u64,
    callers: HashMap<Line, Caller>,
    /// What was decided about visitors whose line was cut.
    away: HashMap<Id, Ruling>,
    /// The valley as it was told last.
    last: Common,
    players: Vec<(u8, String, Look)>,
    crowd: Vec<(u32, std::mem::Discriminant<crate::guests::Phase>)>,
}

/// How somebody gets into the valley of another.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Link {
    Calling,
    /// The host has to say yes.
    Waiting,
    In,
    /// The line was cut, and is being mended.
    Cut,
}

struct Stay {
    host: Id,
    name: String,
    link: Link,
    line: Option<Line>,
    seat: u8,
    glimpse: u32,
    again: f32,
    inside: Option<(u64, Visit)>,
    kept: Option<Own>,
}

#[derive(Default)]
enum Role {
    #[default]
    Alone,
    Host(Box<Host>),
    Visitor(Box<Stay>),
}

/// Whom somebody plays with.
#[derive(Resource, Default)]
pub struct Party {
    net: Option<Net>,
    role: Role,
    pub mates: BTreeMap<u8, Mate>,
    out: Vec<Happening>,
    asks: Vec<Granted>,
    /// Valleys in the same network.
    near: HashSet<Id>,
    /// What known and near valleys say, if they are open.
    greetings: HashMap<Id, Option<Greeting>>,
    greeted: Option<Greeting>,
    pub online: bool,
    pub is_broken: bool,
    glimpses: u32,
    /// Seconds until the next glimpse, news, look at the guests, keeping, and glance at friends.
    clocks: [f32; 5],
}

fn pack(what: &impl Serialize) -> Vec<u8> {
    postcard::to_stdvec(what).expect("everything that is said is plain data")
}

fn unpack<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    postcard::from_bytes(bytes).ok()
}

impl Party {
    /// Gets ready to find others and to be found.
    pub fn start(&mut self, settings: &mut Settings) {
        if self.net.is_none() {
            self.net = Some(Net::start(settings.code()));
            (self.online, self.is_broken) = (false, false);
        }
    }

    fn say(&self, line: Line, what: &impl Serialize) {
        if let Some(net) = &self.net {
            net.say(line, pack(what));
        }
    }

    fn hang_up(&self, line: Line, why: u32) {
        if let Some(net) = &self.net {
            net.hang_up(line, why);
        }
    }

    pub fn has_company(&self) -> bool {
        !self.mates.is_empty()
    }

    pub fn is_open(&self) -> bool {
        matches!(self.role, Role::Host(_))
    }

    /// Plays in the valley of somebody else.
    pub fn is_visiting(&self) -> bool {
        matches!(&self.role, Role::Visitor(stay) if stay.inside.is_some())
    }

    /// The way into another valley, and the name of its host.
    pub fn link(&self) -> Option<(Link, &str)> {
        match &self.role {
            Role::Visitor(stay) => Some((stay.link, &stay.name)),
            _ => None,
        }
    }

    pub fn is_cut(&self) -> bool {
        self.is_visiting() && self.link().is_some_and(|(link, _)| link != Link::In)
    }

    pub fn seat(&self) -> u8 {
        match &self.role {
            Role::Visitor(stay) => stay.seat,
            _ => HOST,
        }
    }

    fn is_anybody_out(&self) -> bool {
        self.mates.values().filter_map(|mate| mate.track.last()).any(|pose| pose.out)
    }

    /// Whether time may fly for everybody else.
    pub fn all_doze(&self) -> bool {
        self.mates.values().all(|mate| mate.track.last().is_some_and(|pose| pose.dozes))
    }

    /// Who is not in bed yet.
    pub fn awake(&self) -> impl Iterator<Item = &str> {
        self.mates.values().filter(|mate| !mate.in_bed).map(|mate| mate.name.as_str())
    }

    pub fn wake_all(&mut self) {
        self.mates.values_mut().for_each(|mate| mate.in_bed = false);
    }

    /// Lets everybody else know.
    pub fn tell(&mut self, happening: Happening) {
        if self.has_company() {
            self.out.push(happening);
        }
    }

    /// Asks the host, who answers with the same if nobody was faster.
    pub fn ask(&mut self, wish: Granted) {
        self.asks.push(wish);
    }

    /// Lets friends in from now on.
    pub fn open(&mut self, play: &Play, settings: &mut Settings) {
        self.start(settings);
        if !self.is_open() {
            let session = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            self.role = Role::Host(Box::new(Host { session, callers: HashMap::new(), away: HashMap::new(), last: play.common(), players: Vec::new(), crowd: Vec::new() }));
        }
    }

    /// Says goodbye to everybody.
    pub fn close(&mut self) {
        if let Role::Host(host) = &self.role {
            host.callers.keys().for_each(|&line| self.hang_up(line, BYE));
        }
        if let Role::Visitor(stay) = &self.role
            && let Some(line) = stay.line
        {
            self.hang_up(line, BYE);
        }
        self.role = Role::Alone;
        self.mates.clear();
        self.out.clear();
        self.asks.clear();
    }

    pub fn visit(&mut self, host: Id, name: &str, settings: &mut Settings) {
        self.start(settings);
        self.close();
        self.role = Role::Visitor(Box::new(Stay { host, name: name.into(), link: Link::Calling, line: None, seat: HOST, glimpse: 0, again: 0.0, inside: None, kept: None }));
        if let Some(net) = &self.net {
            net.call(host);
        }
    }

    /// Takes along what the player has, so that it is there the next time.
    fn keep(&mut self, own: Own, at: Vec2) {
        let Role::Visitor(stay) = &mut self.role else { return };
        let (Some(line), Some((_, visit))) = (stay.line, &stay.inside) else { return };
        let refusals = visit.refusals();
        if stay.kept.as_ref() == Some(&own) {
            return;
        }
        stay.kept = Some(own.clone());
        self.say(line, &Up::Keep { own, at: at.into(), refusals });
    }

    /// Says goodbye, and leaves everything in good order.
    pub fn leave(&mut self, play: &Play, at: Vec2) {
        if let Role::Visitor(stay) = &mut self.role
            && let (Some(line), Some((_, visit))) = (stay.line, &mut stay.inside)
            && let Some(deed) = visit.act(play)
        {
            self.say(line, &Up::Deed(deed));
        }
        self.keep(play.own(), at);
        self.close();
    }

    /// Somebody at the door who has never been here.
    pub fn at_the_door(&self) -> Option<&str> {
        let Role::Host(host) = &self.role else { return None };
        host.callers.values().filter(|c| c.stage == Stage::Knocking).map(|c| c.name.as_str()).min()
    }

    /// Lets them in, or not.
    pub fn answer_door(&mut self, yes: bool, play: &mut Play) {
        let Role::Host(host) = &self.role else { return };
        let Some((&line, _)) = host.callers.iter().filter(|(_, c)| c.stage == Stage::Knocking).min_by(|a, b| a.1.name.cmp(&b.1.name)) else { return };
        if yes {
            self.let_in(line, play);
        } else {
            self.refuse(line, NO);
        }
    }

    fn refuse(&mut self, line: Line, why: u32) {
        self.hang_up(line, why);
        if let Role::Host(host) = &mut self.role {
            host.callers.remove(&line);
        }
    }

    fn let_in(&mut self, line: Line, play: &mut Play) {
        let Role::Host(host) = &mut self.role else { return };
        let Some(seat) = (1..SEATS as u8).find(|seat| host.callers.values().all(|c| c.stage != Stage::In || c.seat != *seat)) else { return self.refuse(line, FULL) };
        let Some(caller) = host.callers.get_mut(&line) else { return };
        let (companion, fresh) = play.welcome(&caller.id.to_string(), &caller.name);
        if fresh {
            companion.own.wear(caller.look.clone());
        }
        let (own, at) = (companion.own.clone(), companion.at);
        let ruling = host.away.remove(&caller.id).filter(|_| caller.again == Some(host.session));
        let resumes = ruling.is_some();
        (caller.stage, caller.seat, caller.ruling) = (Stage::In, seat, ruling.unwrap_or_default());
        caller.told = caller.ruling;
        caller.look = own.look().clone();
        let welcome = Welcome { seat, session: host.session, resumes, fresh, ruling: caller.ruling, common: play.common(), own, at };
        self.mates.insert(seat, Mate::new(caller.name.clone(), caller.look.clone()));
        host.players.clear();
        host.crowd.clear();
        self.say(line, &Down::Welcome(Box::new(welcome)));
    }

    /// Sends the same to all visitors but one.
    fn spread(&self, what: &Down, but: Option<Line>) {
        let (Role::Host(host), Some(net)) = (&self.role, &self.net) else { return };
        let bytes = pack(what);
        host.callers.iter().filter(|(line, c)| c.stage == Stage::In && Some(**line) != but).for_each(|(line, _)| net.say(*line, bytes.clone()));
    }

    /// What is known about a valley: nothing yet, that it is closed, or how it looks there.
    pub fn greeting(&self, id: &Id) -> Option<Option<&Greeting>> {
        self.greetings.get(id).map(Option::as_ref)
    }

    /// Open valleys in the same network.
    pub fn near(&self) -> impl Iterator<Item = (&Id, &Greeting)> {
        self.near.iter().filter_map(|id| Some((id, self.greetings.get(id)?.as_ref()?)))
    }
}

/// Whether time passes in the valley: as long as anybody is out there.
pub fn is_alive(mode: Res<State<Mode>>, party: Res<Party>) -> bool {
    **mode == Mode::World && !party.is_cut() || party.is_anybody_out() && !party.is_cut() && !matches!(**mode, Mode::Title | Mode::Loading)
}

/// Whether this computer decides what happens there.
pub fn governs(mode: Res<State<Mode>>, party: Res<Party>) -> bool {
    !party.is_visiting() && is_alive(mode, party)
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Party>()
        .add_message::<Happened>()
        .add_plugins((buddy::plugin, echo::plugin, joys::plugin, lobby::plugin))
        .add_systems(PreUpdate, listen)
        .add_systems(PostUpdate, speak)
        .add_systems(Last, part.run_if(on_message::<AppExit>).after(save::at_the_end));
}

fn part(mut party: ResMut<Party>, play: Res<Play>, player: Single<&Player>) {
    party.leave(&play, player.at);
    party.net = None;
}

/// Everything that messages from others change.
#[derive(bevy::ecs::system::SystemParam)]
struct Ears<'w, 's> {
    commands: Commands<'w, 's>,
    time: Res<'w, Time<Real>>,
    party: ResMut<'w, Party>,
    play: ResMut<'w, Play>,
    settings: ResMut<'w, Settings>,
    saves: ResMut<'w, Saves>,
    mode: Res<'w, State<Mode>>,
    next: ResMut<'w, NextState<Mode>>,
    map: Res<'w, Map>,
    guests: Query<'w, 's, &'static mut Guest>,
    tidings: ResMut<'w, Tidings>,
    happened: MessageWriter<'w, Happened>,
    granted: MessageWriter<'w, Granted>,
    present: MessageWriter<'w, Present>,
}

fn listen(mut ears: Ears) {
    let Some(net) = &ears.party.net else { return };
    let events = net.events();
    let known: Vec<Id> = ears.settings.friends.iter().filter_map(Friend::id).collect();
    let party = ears.party.bypass_change_detection();
    let dt = ears.time.delta_secs();
    party.clocks[4] -= dt;
    if party.clocks[4] <= 0.0 && matches!(**ears.mode, Mode::Title) {
        party.clocks[4] = GLANCE;
        if let Some(net) = &party.net {
            known.iter().chain(party.near.iter().filter(|id| !known.contains(id))).for_each(|&id| net.peek(id));
        }
    }
    if let Role::Visitor(stay) = &mut party.role
        && stay.again > 0.0
    {
        stay.again -= dt;
        if stay.again <= 0.0
            && let Some(net) = &party.net
        {
            net.call(stay.host);
        }
    }
    events.into_iter().for_each(|event| ears.hear(event));
}

impl Ears<'_, '_> {
    fn hear(&mut self, event: Call) {
        let party = self.party.bypass_change_detection();
        match event {
            Call::Online => party.online = true,
            Call::Broken(why) => {
                warn!("There is no network: {why}");
                party.is_broken = true;
                party.net = None;
            }
            Call::Near(id, true) => {
                party.near.insert(id);
                if let Some(net) = &party.net {
                    net.peek(id);
                }
            }
            Call::Near(id, false) => _ = party.near.remove(&id),
            Call::Seen(id, greeting) => _ = party.greetings.insert(id, greeting.and_then(|bytes| unpack(&bytes))),
            Call::Joined { line, id, called: false } => match &mut party.role {
                Role::Host(host) => {
                    let caller = Caller { id, name: String::new(), look: Look::default(), seat: HOST, stage: Stage::New, ruling: Ruling::default(), told: Ruling::default(), glimpse: 0, again: None };
                    host.callers.insert(line, caller);
                }
                _ => party.hang_up(line, CLOSED),
            },
            Call::Joined { line, id, called: true } => match &mut party.role {
                Role::Visitor(stay) if stay.host == id => {
                    (stay.line, stay.glimpse) = (Some(line), 0);
                    let again = stay.inside.as_ref().map(|(session, _)| *session);
                    let look = self.play.look.clone();
                    party.say(line, &Up::Hello { rules: RULES.into(), name: self.settings.name(), look, again });
                }
                _ => party.hang_up(line, BYE),
            },
            Call::Said(line, bytes) => match &party.role {
                Role::Host(host) if host.callers.contains_key(&line) => match unpack(&bytes) {
                    Some(letter) => self.read_up(line, letter),
                    None => party.refuse(line, OLD),
                },
                Role::Visitor(stay) if stay.line == Some(line) => match unpack(&bytes) {
                    Some(letter) => self.read_down(line, letter),
                    None => self.give_up(Some(OLD)),
                },
                _ => {}
            },
            Call::Quick(line, bytes) => {
                let Some((count, poses)) = unpack::<(u32, Vec<(u8, Pose)>)>(&bytes) else { return };
                let now = self.time.elapsed_secs();
                match &mut party.role {
                    Role::Host(host) => {
                        let Some(caller) = host.callers.get_mut(&line).filter(|c| c.stage == Stage::In && c.glimpse < count) else { return };
                        caller.glimpse = count;
                        if let (Some(mate), Some((_, pose))) = (party.mates.get_mut(&caller.seat), poses.first()) {
                            mate.track.push(now, *pose);
                        }
                    }
                    Role::Visitor(stay) if stay.line == Some(line) && stay.glimpse < count => {
                        stay.glimpse = count;
                        for (seat, pose) in poses {
                            if let Some(mate) = party.mates.get_mut(&seat) {
                                mate.track.push(now, pose);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Call::Quality { .. } => {}
            Call::Lost(line, why) => match &mut party.role {
                Role::Host(host) => {
                    let Some(caller) = host.callers.remove(&line).filter(|c| c.stage == Stage::In) else { return };
                    host.away.insert(caller.id, caller.ruling);
                    host.players.clear();
                    party.mates.remove(&caller.seat);
                    self.tidings.left(&caller.name, why.is_none());
                }
                Role::Visitor(stay) if stay.line == Some(line) => {
                    stay.line = None;
                    match why {
                        None if stay.inside.is_some() => (stay.link, stay.again) = (Link::Cut, 0.01),
                        _ => self.give_up(why),
                    }
                }
                _ => {}
            },
            Call::Missed(id, why) => match &mut party.role {
                Role::Visitor(stay) if stay.host == id && stay.inside.is_some() => stay.again = AGAIN,
                Role::Visitor(stay) if stay.host == id => self.give_up(why),
                _ => {}
            },
        }
    }

    /// The way into the valley is closed for now.
    fn give_up(&mut self, why: Option<u32>) {
        let party = self.party.bypass_change_detection();
        let Some((_, name)) = party.link() else { return };
        self.tidings.failure = Some(lobby::Failure {
            name: name.into(),
            why: match why {
                None => "far",
                Some(CLOSED | BYE) if party.is_visiting() => "over",
                Some(OLD) => "old",
                Some(FULL) => "full",
                Some(NO) => "no",
                Some(_) => "closed",
            },
        });
        let was_inside = party.is_visiting();
        party.close();
        if was_inside {
            go_home(&mut self.commands, &mut self.play, &mut self.saves, &mut self.next);
        }
    }

    fn read_up(&mut self, line: Line, letter: Up) {
        let party = self.party.bypass_change_detection();
        let Role::Host(host) = &mut party.role else { return };
        let Some(caller) = host.callers.get_mut(&line) else { return };
        let (seat, id, inside) = (caller.seat, caller.id, caller.stage == Stage::In);
        match letter {
            Up::Hello { rules, name, look, again } => {
                if rules != RULES {
                    return party.refuse(line, OLD);
                }
                (caller.name, caller.look, caller.again) = (name.chars().take(crate::settings::LONGEST_NAME).collect(), look, again);
                let name = caller.name.clone();
                let old = host.callers.iter().find(|(l, c)| **l != line && c.id == id).map(|(l, _)| *l);
                let before = old.and_then(|old| host.callers.remove(&old));
                if let (Some(old), Some(before)) = (old, &before) {
                    host.away.insert(id, before.ruling);
                    party.mates.remove(&before.seat);
                    party.hang_up(old, BYE);
                }
                if self.play.companions.contains_key(&id.to_string()) {
                    party.let_in(line, &mut self.play);
                    if before.is_none() {
                        self.tidings.came(&name);
                    }
                } else if let Role::Host(host) = &mut party.role
                    && let Some(caller) = host.callers.get_mut(&line)
                {
                    caller.stage = Stage::Knocking;
                    party.say(line, &Down::Wait { name: self.settings.name() });
                }
            }
            _ if !inside => {}
            Up::Deed(sent) => {
                let before = caller.ruling.refusals;
                caller.ruling.judge(&mut self.play, &sent);
                if caller.ruling.refusals == before && sent.refusals == before
                    && let Some(companion) = self.play.companions.get_mut(&id.to_string())
                {
                    companion.own.carry(sent.goods);
                }
            }
            Up::Keep { own, at, refusals } => {
                if refusals != caller.ruling.refusals {
                    return;
                }
                caller.look = own.look().clone();
                if let Some(mate) = party.mates.get_mut(&seat)
                    && mate.look != caller.look
                {
                    mate.look = caller.look.clone();
                }
                if let Some(companion) = self.play.bypass_change_detection().companions.get_mut(&id.to_string()) {
                    (companion.own, companion.at) = (own, Some(at));
                }
            }
            Up::Ask(wish) => {
                if self.guests.iter_mut().any(|mut guest| guest.grant(&self.map, wish)) {
                    party.say(line, &Down::Granted(wish));
                }
            }
            Up::Tell(happening) => {
                if let Happening::Hand(to, _) = happening
                    && to != HOST
                {
                    if let Some((&to, _)) = host.callers.iter().find(|(_, c)| c.stage == Stage::In && c.seat == to) {
                        party.say(to, &Down::From(seat, happening));
                    }
                    return;
                }
                if !matches!(happening, Happening::Hand(..)) {
                    party.spread(&Down::From(seat, happening.clone()), Some(line));
                }
                self.happens(seat, happening);
            }
        }
    }

    fn happens(&mut self, seat: u8, happening: Happening) {
        let party = self.party.bypass_change_detection();
        if let Happening::InBed(yes) = happening
            && let Some(mate) = party.mates.get_mut(&seat)
        {
            mate.in_bed = yes;
        }
        self.happened.write(Happened(seat, happening));
    }

    fn read_down(&mut self, line: Line, letter: Down) {
        let party = self.party.bypass_change_detection();
        let Role::Visitor(stay) = &mut party.role else { return };
        match letter {
            Down::Wait { name } => (stay.link, stay.name) = (Link::Waiting, name),
            Down::Welcome(welcome) => {
                let Welcome { seat, session, resumes, fresh, ruling, common, own, at } = *welcome;
                (stay.link, stay.seat, stay.again) = (Link::In, seat, 0.0);
                if resumes && let Some((_, visit)) = &mut stay.inside {
                    visit.act(&self.play);
                    visit.hear(&mut self.play, ruling, common.into());
                    let unheard: Vec<Up> = visit.unheard().cloned().map(Up::Deed).collect();
                    stay.kept = None;
                    unheard.iter().for_each(|deed| party.say(line, deed));
                    return;
                }
                self.play.0 = Game::joining(common, own);
                stay.inside = Some((session, Visit::new(&self.play)));
                stay.kept = None;
                let friend = Friend::new(&stay.host, &stay.name);
                self.settings.remember(friend);
                self.saves.current = None;
                self.tidings.failure = None;
                self.commands.trigger(Opened);
                let at = at.map_or_else(|| doorstep(&self.map) + Vec2::X * 14.0 * seat as f32, Vec2::from);
                {
                    self.commands.queue(move |world: &mut World| {
                        let mut player = world.query::<&mut Player>().single_mut(world).expect("there is one player");
                        player.at = at;
                        player.back = at;
                        let view = world.query::<&Player>().single(world).map(|player| world.resource::<Map>().view(player)).expect("there is one player");
                        world.resource_mut::<Focus>().cut(view);
                    });
                }
                self.next.set(if fresh { Mode::Mirror } else { Mode::World });
            }
            Down::Valley(ruling, news) => {
                let Some((_, visit)) = &mut stay.inside else { return };
                let play = self.play.bypass_change_detection();
                let mine = visit.act(play);
                let loud = !news.is_quiet();
                let refused = visit.hear(play, ruling, news);
                if let Some(sent) = mine {
                    party.say(line, &Up::Deed(sent));
                }
                if refused {
                    self.tidings.refused();
                }
                if refused || loud || **self.mode == Mode::World {
                    self.play.set_changed();
                }
            }
            Down::Players(players) => {
                let me = stay.seat;
                if let Some((_, name, _)) = players.iter().find(|p| p.0 == HOST) {
                    stay.name.clone_from(name);
                    let friend = Friend::new(&stay.host, name);
                    self.settings.remember(friend);
                }
                let here: Vec<u8> = players.iter().map(|p| p.0).filter(|seat| *seat != me).collect();
                let first = party.mates.is_empty();
                party.mates.retain(|seat, mate| {
                    let stays = here.contains(seat);
                    if !stays {
                        self.tidings.left(&mate.name, false);
                    }
                    stays
                });
                for (seat, name, look) in players.into_iter().filter(|p| p.0 != me) {
                    if !first && !party.mates.contains_key(&seat) {
                        self.tidings.came(&name);
                    }
                    let mate = party.mates.entry(seat).or_insert_with(|| Mate::new(name.clone(), look.clone()));
                    (mate.name, mate.look) = (name, look);
                }
            }
            Down::Crowd(crowd) => _ = self.present.write(Present(crowd)),
            Down::Granted(wish) => _ = self.granted.write(wish),
            Down::From(seat, happening) => self.happens(seat, happening),
        }
    }
}

/// Back to the title, with the own valley behind it.
pub fn go_home(commands: &mut Commands, play: &mut Play, saves: &mut Saves, next: &mut NextState<Mode>) {
    saves.look();
    saves.current = saves.newest();
    play.0 = saves.current.and_then(save::load).unwrap_or_else(save::new_game);
    commands.trigger(Opened);
    next.set(Mode::Title);
}

fn speak(
    time: Res<Time<Real>>,
    mode: Res<State<Mode>>,
    settings: Res<Settings>,
    sheets: Res<Sheets>,
    play: Res<Play>,
    player: Single<(&Player, &Animation, &Sprite, &Transform)>,
    guests: Query<&Guest>,
    mut party: ResMut<Party>,
) {
    let party = party.bypass_change_detection();
    let Some(net) = &party.net else { return };
    let dt = time.delta_secs();
    let mut due = [false; 4];
    for ((clock, due), every) in party.clocks.iter_mut().zip(&mut due).zip([GLIMPSE, TELL, CROWD, KEEP]) {
        *clock -= dt;
        if *clock <= 0.0 {
            *clock = (*clock + every).max(0.0);
            *due = true;
        }
    }
    let [glimpse, tell, crowd, keep] = due;
    let greeting = party.is_open().then(|| Greeting { rules: RULES.into(), name: settings.name(), day: play.day, players: party.mates.len() as u8 + 1 });
    if party.greeted != greeting {
        net.greet(greeting.as_ref().map(pack));
        party.greeted = greeting;
    }
    let out = std::mem::take(&mut party.out);
    let asks = std::mem::take(&mut party.asks);
    let (me, animation, sprite, transform) = player.into_inner();
    let pose = || buddy::pose(**mode, me, play.cup.is_some(), animation, sprite, transform, &sheets);
    match &mut party.role {
        Role::Alone => {}
        Role::Host(host) => {
            if !host.callers.values().any(|c| c.stage == Stage::In) {
                return;
            }
            let mut letters: Vec<Down> = Vec::new();
            let mut players = vec![(HOST, settings.name(), play.look.clone())];
            players.extend(party.mates.iter().map(|(seat, mate)| (*seat, mate.name.clone(), mate.look.clone())));
            if host.players != players {
                host.players.clone_from(&players);
                letters.push(Down::Players(players));
            }
            let now: Vec<_> = guests.iter().map(Guest::state).collect();
            if crowd || host.crowd != now {
                host.crowd = now;
                letters.push(Down::Crowd(guests.iter().cloned().collect()));
            }
            // Whoever hears of the morning has to know what it looks like.
            if tell || out.iter().any(|h| matches!(h, Happening::Dawn { .. })) {
                let news = play.news(&mut host.last);
                for (line, caller) in host.callers.iter_mut().filter(|(_, c)| c.stage == Stage::In) {
                    if caller.told != caller.ruling || !news.is_empty() {
                        caller.told = caller.ruling;
                        net.say(*line, pack(&Down::Valley(caller.ruling, news.clone())));
                    }
                }
            }
            if glimpse {
                party.glimpses += 1;
                let mine = pose();
                for (line, caller) in host.callers.iter().filter(|(_, c)| c.stage == Stage::In) {
                    let others = party.mates.iter().filter(|(seat, _)| **seat != caller.seat).filter_map(|(seat, mate)| Some((*seat, *mate.track.last()?)));
                    let poses: Vec<(u8, Pose)> = std::iter::once((HOST, mine)).chain(others).collect();
                    net.quick(*line, pack(&(party.glimpses, poses)));
                }
            }
            for happening in out {
                let to = match happening {
                    Happening::Hand(to, _) => Some(to),
                    _ => None,
                };
                match to {
                    None => letters.push(Down::From(HOST, happening)),
                    Some(to) => host.callers.iter().filter(|(_, c)| c.stage == Stage::In && c.seat == to).for_each(|(line, _)| net.say(*line, pack(&Down::From(HOST, happening.clone())))),
                }
            }
            letters.iter().for_each(|letter| party.spread(letter, None));
        }
        Role::Visitor(stay) => {
            let (Link::In, Some(line), Some((_, visit))) = (stay.link, stay.line, &mut stay.inside) else { return };
            if let Some(sent) = visit.act(&play) {
                net.say(line, pack(&Up::Deed(sent)));
            }
            asks.into_iter().for_each(|wish| net.say(line, pack(&Up::Ask(wish))));
            out.into_iter().for_each(|happening| net.say(line, pack(&Up::Tell(happening))));
            if glimpse {
                party.glimpses += 1;
                net.quick(line, pack(&(party.glimpses, vec![(stay.seat, pose())])));
            }
            if keep {
                party.keep(play.own(), me.at);
            }
        }
    }
}
