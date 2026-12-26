//! What has to be read and pressed to play together: who is there, who is at the door, what friends say, and that the line is cut.

use bevy::prelude::*;
use coffee_net::Id;
use coffee_text::tr;

use super::{Happened, Happening, Link, Party, buddy::COLOURS, go_home};
use crate::{
    Mode, Play,
    controls::{Aside, Control, Controls},
    fx::{Fx, Scenery},
    player::Player,
    save::Saves,
    settings::{Friend, Settings},
    typing::Typing,
    ui::{CREAM, GOLD, INK, SHADE, SOFT, Ui, set_text},
};

/// Signs over the head on the keys 1 to 5.
const SIGNS: [&str; 5] = ["heart", "espresso", "hand", "bell", "moon"];
const LONGEST_LINE: usize = 100;

/// Why the way into a valley ended.
#[derive(Clone, PartialEq)]
pub struct Failure {
    pub name: String,
    pub why: &'static str,
}

impl Failure {
    pub fn words(&self) -> String {
        let name = self.name.as_str();
        match self.why {
            "far" => tr!("line-far", name = name),
            "over" => tr!("line-over", name = name),
            "old" => tr!("line-old", name = name),
            "full" => tr!("line-full", name = name),
            "no" => tr!("line-no", name = name),
            "self" => tr!("line-self").into(),
            "code" => tr!("line-code").into(),
            _ => tr!("line-closed", name = name),
        }
    }
}

/// What the network has to tell to the player.
#[derive(Resource, Default)]
pub struct Tidings {
    notes: Vec<(&'static str, String)>,
    rings: bool,
    pub failure: Option<Failure>,
}

impl Tidings {
    pub fn came(&mut self, name: &str) {
        self.notes.push(("heart", tr!("friend-came", name = name)));
        self.rings = true;
    }

    pub fn left(&mut self, name: &str, cut: bool) {
        self.notes.push(("moon", if cut { tr!("friend-lost", name = name) } else { tr!("friend-left", name = name) }));
    }

    pub fn refused(&mut self) {
        self.notes.push(("hand", tr!("friend-faster").into()));
    }
}

#[derive(Clone, PartialEq)]
pub enum Door {
    Looking,
    Closed,
    Open { day: u32, players: u8 },
    /// They play another version of the game.
    Other,
}

#[derive(Clone, PartialEq)]
pub struct Valley {
    pub id: Id,
    pub name: String,
    pub state: Door,
    pub near: bool,
}

/// Everything the menus say about playing together. Changes only when they have to be drawn again.
#[derive(Resource, Default, Clone, PartialEq)]
pub struct Lobby {
    pub code: String,
    pub name: String,
    pub typed: Option<String>,
    pub valleys: Vec<Valley>,
    pub link: Option<(Link, String)>,
    pub failure: Option<Failure>,
    pub is_broken: bool,
    pub is_open: bool,
    pub is_visiting: bool,
    pub here: Vec<String>,
}

#[derive(Component)]
struct DoorCard;
#[derive(Component)]
struct DoorWords;
#[derive(Component)]
struct CutScreen;
#[derive(Component)]
struct CutWords;
#[derive(Component)]
struct ChatLine;
#[derive(Component)]
struct ChatWords;

/// A line of chat is being written, and not something in a menu.
#[derive(Resource, Default)]
struct Chatting(bool);

pub fn plugin(app: &mut App) {
    app.init_resource::<Tidings>()
        .init_resource::<Lobby>()
        .init_resource::<Chatting>()
        .add_systems(PostStartup, build)
        .add_systems(PreUpdate, look.after(super::listen))
        .add_systems(Update, (announce, answer, wait, (sign, chat).run_if(in_state(Mode::World)), stop_chat.run_if(not(in_state(Mode::World))), overhear));
}

fn build(mut commands: Commands, ui: Ui) {
    let line = |node: Node| Node { position_type: PositionType::Absolute, width: percent(100), justify_content: JustifyContent::Center, ..node };
    let card = |padding: UiRect| Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(6), padding, max_width: px(900), ..default() };
    commands.spawn((DoorCard, line(Node { top: px(96), ..default() }), GlobalZIndex(12), Visibility::Hidden)).with_children(|line| {
        line.spawn((ui.frame(false), card(UiRect::axes(px(34), px(22))))).with_children(|card| {
            card.spawn((DoorWords, ui.text("", 30.0, CREAM)));
            card.spawn(ui.text(tr!("keys-door"), 24.0, GOLD));
        });
    });
    commands.spawn((ChatLine, line(Node { bottom: px(150), ..default() }), GlobalZIndex(12), Visibility::Hidden)).with_children(|line| {
        line.spawn((card(UiRect::axes(px(22), px(10))), BackgroundColor(SHADE.with_alpha(0.85)))).with_children(|card| {
            card.spawn((ChatWords, ui.text("", 28.0, CREAM)));
            card.spawn(ui.text(tr!("keys-chat"), 20.0, SOFT));
        });
    });
    let whole = Node { height: percent(100), align_items: AlignItems::Center, ..default() };
    commands.spawn((CutScreen, line(whole), BackgroundColor(INK.with_alpha(0.72)), GlobalZIndex(20), Visibility::Hidden)).with_children(|line| {
        line.spawn((ui.frame(false), card(UiRect::axes(px(50), px(40))))).with_children(|card| {
            card.spawn((CutWords, ui.text("", 34.0, CREAM)));
            card.spawn(ui.text(tr!("line-cut.about"), 24.0, SOFT));
            card.spawn(ui.text(tr!("keys-cut"), 24.0, GOLD));
        });
    });
}

fn look(mode: Res<State<Mode>>, party: Res<Party>, settings: Res<Settings>, typing: Res<Typing>, tidings: Res<Tidings>, mut lobby: ResMut<Lobby>) {
    if !matches!(**mode, Mode::Title | Mode::Paused) {
        return;
    }
    let state = |id: &Id| match party.greeting(id) {
        None => Door::Looking,
        Some(None) => Door::Closed,
        Some(Some(greeting)) if !greeting.is_playable() => Door::Other,
        Some(Some(greeting)) => Door::Open { day: greeting.day, players: greeting.players },
    };
    let me = settings.id();
    let mut valleys: Vec<Valley> = settings.friends.iter().filter_map(|friend| friend.id().map(|id| Valley { id, name: friend.name.clone(), state: state(&id), near: false })).collect();
    for (id, greeting) in party.near() {
        match valleys.iter_mut().find(|valley| valley.id == *id) {
            Some(valley) => (valley.near, valley.name) = (true, greeting.name.clone()),
            None if Some(*id) != me => valleys.push(Valley { id: *id, name: greeting.name.clone(), state: state(id), near: true }),
            None => {}
        }
    }
    valleys.sort_by_key(|valley| !matches!(valley.state, Door::Open { .. }));
    lobby.set_if_neq(Lobby {
        code: settings.shown_code(),
        name: settings.name(),
        typed: typing.shown(),
        valleys,
        link: party.link().map(|(link, name)| (link, name.into())),
        failure: tidings.failure.clone(),
        is_broken: party.is_broken,
        is_open: party.is_open(),
        is_visiting: party.is_visiting(),
        here: party.mates.values().map(|mate| mate.name.clone()).collect(),
    });
}

fn announce(mode: Res<State<Mode>>, mut tidings: ResMut<Tidings>, mut fx: Fx) {
    if matches!(**mode, Mode::Title | Mode::Loading) {
        return;
    }
    if std::mem::take(&mut tidings.bypass_change_detection().rings) {
        fx.sounds.play("ui_yes");
        fx.sounds.play("doorbell");
    }
    tidings.bypass_change_detection().notes.drain(..).for_each(|(icon, words)| fx.news.note(icon, words));
}

/// Somebody knocks who has never been here.
fn answer(
    controls: Res<Controls>,
    mode: Res<State<Mode>>,
    mut party: ResMut<Party>,
    mut play: ResMut<Play>,
    mut settings: ResMut<Settings>,
    mut tidings: ResMut<Tidings>,
    card: Single<&mut Visibility, With<DoorCard>>,
    mut words: Single<&mut Text, With<DoorWords>>,
    mut sounds: crate::sound::Sounds,
    mut last: Local<Option<String>>,
) {
    let mut card = card.into_inner();
    let name = party.at_the_door().filter(|_| **mode != Mode::Title).map(String::from);
    card.set_if_neq(if name.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    if name.is_some() && *last != name {
        sounds.play("doorbell");
    }
    last.clone_from(&name);
    let Some(name) = name else { return };
    set_text(&mut words, tr!("at-the-door", name = name.as_str()));
    let yes = controls.just_pressed(Control::Yes);
    if yes || controls.just_pressed(Control::No) {
        party.answer_door(yes, &mut play);
        settings.open = true;
        if yes {
            tidings.came(&name);
        }
    }
}

/// The line is cut. The valley waits until it is mended, or until somebody has enough.
fn wait(
    mut commands: Commands,
    aside: Res<Aside>,
    time: Res<Time<Real>>,
    mut party: ResMut<Party>,
    mut play: ResMut<Play>,
    mut saves: ResMut<Saves>,
    mut next: ResMut<NextState<Mode>>,
    screen: Single<&mut Visibility, With<CutScreen>>,
    mut words: Single<&mut Text, With<CutWords>>,
) {
    let mut screen = screen.into_inner();
    screen.set_if_neq(if party.is_cut() { Visibility::Inherited } else { Visibility::Hidden });
    if !party.is_cut() {
        return;
    }
    if let Some((_, name)) = party.link() {
        set_text(&mut words, format!("{}{}", tr!("line-cut", name = name), ".".repeat(1 + (time.elapsed_secs() * 1.5) as usize % 3)));
    }
    if aside.0.contains(&Control::Back) {
        party.close();
        go_home(&mut commands, &mut play, &mut saves, &mut next);
    }
}

fn sign(controls: Res<Controls>, party: Res<Party>, player: Single<&Player>, mut fx: Fx) {
    let pressed = (0..SIGNS.len()).find(|i| controls.just_pressed(Control::Sign(*i as u8)));
    if let Some(i) = pressed.filter(|_| party.has_company()) {
        fx.icon(player.at, SIGNS[i]);
        fx.sounds.play_at("pop", 0.6, 1.1 + 0.08 * i as f32);
    }
}

fn chat(
    controls: Res<Controls>,
    mut party: ResMut<Party>,
    mut typing: ResMut<Typing>,
    mut chatting: ResMut<Chatting>,
    player: Single<&Player>,
    line: Single<&mut Visibility, With<ChatLine>>,
    mut words: Single<&mut Text, With<ChatWords>>,
    mut fx: Scenery,
) {
    let mut line = line.into_inner();
    if controls.just_pressed(Control::Chat) && party.has_company() && !typing.is_on() {
        typing.begin("", LONGEST_LINE);
        chatting.0 = true;
    }
    if chatting.0 {
        if let Some(shown) = typing.shown() {
            set_text(&mut words, shown);
        }
        match typing.finished() {
            Some(Some(text)) if !text.is_empty() => {
                fx.say(player.at, &text);
                fx.sounds.play("ui_yes");
                party.tell(Happening::Chat(text));
                chatting.0 = false;
            }
            Some(_) => chatting.0 = false,
            None => {}
        }
    }
    line.set_if_neq(if chatting.0 { Visibility::Inherited } else { Visibility::Hidden });
}

fn stop_chat(mut typing: ResMut<Typing>, mut chatting: ResMut<Chatting>, line: Single<&mut Visibility, With<ChatLine>>) {
    if chatting.0 {
        chatting.0 = false;
        typing.stop();
        line.into_inner().set_if_neq(Visibility::Hidden);
    }
}

/// Words and cups from friends.
fn overhear(mut happened: MessageReader<Happened>, mut party: ResMut<Party>, mut play: ResMut<Play>, mut fx: Scenery) {
    for Happened(seat, happening) in happened.read() {
        let Some(mate) = party.mates.get(seat) else { continue };
        match happening {
            Happening::Chat(text) => {
                if let Some(at) = mate.at() {
                    fx.say(at, text);
                }
                fx.news.note("letter", tr!("friend-says", name = mate.name.as_str(), text = text.as_str()));
                fx.sounds.play("pop");
            }
            Happening::Hand(_, coffee) if play.cup.is_none() => {
                fx.news.note("espresso", tr!("got-cup", name = mate.name.as_str()));
                fx.sounds.play("cup_down");
                play.cup = Some(*coffee);
            }
            // Both hands are full: it goes back.
            Happening::Hand(_, coffee) => {
                let back = Happening::Hand(*seat, *coffee);
                party.bypass_change_detection().tell(back);
            }
            _ => {}
        }
    }
}

/// Who plays along, each in the colour of their name.
pub fn show_players(panel: &mut ChildSpawnerCommands, ui: &Ui, me: &str, seat: u8, party: &Party) {
    panel.spawn(Node { column_gap: px(22), flex_wrap: FlexWrap::Wrap, margin: px(6).vertical(), ..default() }).with_children(|row| {
        row.spawn(ui.text(me, 28.0, COLOURS[seat as usize % COLOURS.len()]));
        for (seat, mate) in &party.mates {
            row.spawn(ui.text(&mate.name, 28.0, COLOURS[*seat as usize % COLOURS.len()]));
        }
    });
}

/// A new valley to visit from a code that was typed in.
pub fn find(code: &str, settings: &mut Settings) -> Result<Friend, Failure> {
    let failure = |why| Failure { name: String::new(), why };
    let code: coffee_net::Code = code.parse().map_err(|()| failure("code"))?;
    if code == settings.code() {
        return Err(failure("self"));
    }
    Ok(Friend::new(&code.id(), tr!("your-friend")))
}
