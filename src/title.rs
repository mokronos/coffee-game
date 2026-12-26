//! The first screen, the pause menu and the settings.

use std::time::SystemTime;

use coffee_text::{self as text, tr};
use bevy::{clipboard::Clipboard, ecs::system::SystemParam, prelude::*};
use coffee_net::Id;

use crate::{
    Mode, Play,
    controls::{Control, Controls},
    list::{List, fit},
    player::{Focus, Player},
    save::{self, Opened, SLOTS, Saves, Slot},
    together::{Link, Party, go_home, lobby::{self, Door, Lobby, Tidings, Valley}},
    typing::Typing,
    settings::{LONGEST_NAME, STEPS, Settings, TEXT_SPEEDS},
    light::Moment,
    sound::Sounds,
    ui::{CREAM, GOLD, INK, SHADE, SOFT, Ui, spacer},
};

pub const NAME: &str = "The Last Stop";
/// The cafe with its lights on, a little to the right of the menu.
const VIEW: Vec2 = Vec2::new(1296.0, 744.0);
const EVENING: f32 = 18.9;

#[derive(Resource, Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Main,
    Settings,
    Keys,
    Slots,
    PutAway(usize),
    /// Whose valley to play in.
    Together,
    /// On the way into another valley.
    Way,
    /// Letting friends in, while playing.
    Invite,
}

#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Host,
    Valley(Id),
    Code,
    Name,
    CancelWay,
    LetIn,
    Copy,
    Continue,
    New,
    Slot(usize),
    PutAway(usize),
    Resume,
    ToTitle,
    Quit,
    Open(Page),
    Master,
    Music,
    Effects,
    Ambience,
    Language,
    Fullscreen,
    TextSpeed,
    Shake,
    Arrow,
}

#[derive(Component)]
struct Sheet;

const KEYS: [&str; 19] = ["walk", "sprint", "dash", "use", "other", "pack", "throw", "furnish", "notebook", "skills", "belt", "map", "back", "work", "mouse", "hug", "chat", "sign", "door"];

pub fn plugin(app: &mut App) {
    app.init_resource::<Page>()
        .init_resource::<Typed>()
        .add_systems(OnEnter(Mode::Title), |mut moment: ResMut<Moment>, mut focus: ResMut<Focus>, mut saves: ResMut<Saves>| {
            saves.look();
            moment.0 = Some(EVENING);
            focus.jump((VIEW, 1.0));
        })
        .add_systems(OnExit(Mode::Title), |mut moment: ResMut<Moment>, mut focus: ResMut<Focus>| {
            moment.0 = None;
            focus.on = None;
        })
        .add_systems(Update, (|time: Res<Time>, mut focus: ResMut<Focus>| focus.on = Some((VIEW + Vec2::X * 26.0 * (time.elapsed_secs() * 0.1).sin(), 1.0))).run_if(in_state(Mode::Title)));
    for mode in [Mode::Title, Mode::Paused] {
        app.add_systems(OnEnter(mode), open).add_systems(Update, (fill_in, arrive, choose, draw).chain().run_if(in_state(mode)));
    }
}

fn choices(mode: Mode, page: Page, saves: &Saves, lobby: &Lobby) -> Vec<Choice> {
    use Choice::*;
    match page {
        Page::Main if mode == Mode::Paused => vec![Resume, Open(Page::Invite), Open(Page::Settings), Open(Page::Keys), ToTitle, Quit],
        Page::Main if saves.newest().is_some() => vec![Continue, Open(Page::Together), New, Open(Page::Slots), Open(Page::Settings), Open(Page::Keys), Quit],
        Page::Main => vec![New, Open(Page::Together), Open(Page::Settings), Open(Page::Keys), Quit],
        Page::Settings => vec![Master, Music, Effects, Ambience, Language, Fullscreen, TextSpeed, Arrow, Shake, Open(Page::Main)],
        Page::Keys => vec![Open(Page::Main)],
        Page::Together => [Host].into_iter().chain(lobby.valleys.iter().map(|valley| Valley(valley.id))).chain([Code, Name, Open(Page::Main)]).collect(),
        Page::Way => vec![CancelWay],
        Page::Invite if lobby.is_visiting => vec![Open(Page::Main)],
        Page::Invite if lobby.is_open => vec![LetIn, Copy, Open(Page::Main)],
        Page::Invite => vec![LetIn, Open(Page::Main)],
        Page::Slots => (0..SLOTS).map(Slot).chain([Open(Page::Main)]).collect(),
        Page::PutAway(slot) => vec![Open(Page::Slots), PutAway(slot)],
    }
}

/// Whoever comes back because a valley was closed sees why.
fn open(mut commands: Commands, mode: Res<State<Mode>>, saves: Res<Saves>, lobby: Res<Lobby>, tidings: Res<Tidings>, mut page: ResMut<Page>, mut list: ResMut<List>) {
    *page = if **mode == Mode::Title && tidings.failure.is_some() { Page::Together } else { Page::Main };
    *list = List::new(choices(**mode, *page, &saves, &lobby).len());
    let here = DespawnOnExit(**mode);
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    commands.spawn((here, Sheet, whole, BackgroundColor(if **mode == Mode::Paused { SHADE } else { Color::NONE })));
}

fn label(page: Page, choice: Choice, settings: &Settings, lobby: &Lobby) -> (&'static str, String) {
    let on = |on: bool| if on { tr!("setting-on") } else { tr!("setting-off") }.to_string();
    let volume = |steps: u8| format!("{}{}", "|".repeat(steps as usize), ".".repeat((STEPS - steps) as usize));
    match choice {
        Choice::Continue => (tr!("continue"), String::new()),
        Choice::New => (tr!("new-game"), String::new()),
        Choice::Slot(_) | Choice::Open(Page::PutAway(_)) => ("", String::new()),
        Choice::PutAway(_) => (tr!("remove-yes"), String::new()),
        Choice::Resume => (tr!("resume"), String::new()),
        Choice::ToTitle => (if lobby.is_visiting { tr!("leave-valley") } else { tr!("to-title") }, String::new()),
        Choice::Host => (tr!("open-mine"), String::new()),
        Choice::Valley(_) => ("", String::new()),
        Choice::Code => (tr!("enter-code"), String::new()),
        Choice::Name => (tr!("my-name"), lobby.name.clone()),
        Choice::CancelWay => (tr!("cancel"), String::new()),
        Choice::LetIn => (tr!("let-in"), on(lobby.is_open)),
        Choice::Copy => (tr!("copy-code"), String::new()),
        Choice::Open(Page::Together | Page::Way | Page::Invite) => (tr!("together"), String::new()),
        Choice::Quit => (tr!("quit"), String::new()),
        Choice::Open(Page::Main) => (tr!("back"), String::new()),
        Choice::Open(Page::Settings) => (tr!("settings"), String::new()),
        Choice::Open(Page::Keys) => (tr!("keys"), String::new()),
        Choice::Open(Page::Slots) => (if page == Page::Main { tr!("load-game") } else { tr!("remove-no") }, String::new()),
        Choice::Master => (tr!("setting-volume"), volume(settings.master)),
        Choice::Music => (tr!("setting-music"), volume(settings.music)),
        Choice::Effects => (tr!("setting-sounds"), volume(settings.effects)),
        Choice::Ambience => (tr!("setting-nature"), volume(settings.ambience)),
        Choice::Language => (tr!("setting-language"), text::own_name(text::spoken()).into()),
        Choice::Fullscreen => (tr!("setting-fullscreen"), on(settings.fullscreen)),
        Choice::TextSpeed => (tr!("setting-text"), text::name("speed", TEXT_SPEEDS[settings.text_speed.min(TEXT_SPEEDS.len() - 1)].0).into()),
        Choice::Shake => (tr!("setting-shake"), on(settings.shake)),
        Choice::Arrow => (tr!("setting-arrow"), on(settings.arrow)),
    }
}

/// The next pages of the menu, and which game is played.
#[derive(SystemParam)]
struct Desk<'w, 's> {
    commands: Commands<'w, 's>,
    mode: Res<'w, State<Mode>>,
    page: ResMut<'w, Page>,
    list: ResMut<'w, List>,
    saves: ResMut<'w, Saves>,
    play: ResMut<'w, Play>,
    next: ResMut<'w, NextState<Mode>>,
    settings: ResMut<'w, Settings>,
    party: ResMut<'w, Party>,
    lobby: Res<'w, Lobby>,
    tidings: ResMut<'w, Tidings>,
    typing: ResMut<'w, Typing>,
}

/// What is typed in right now.
#[derive(Clone, Copy, PartialEq)]
enum Field {
    Code,
    Name,
}

/// Letters of a code, with room for however somebody divides it.
const LONGEST_CODE: usize = 24;

impl Desk<'_, '_> {
    fn open(&mut self, page: Page) {
        let row = match (page, *self.page) {
            (Page::Slots, Page::PutAway(slot)) => slot,
            (Page::Slots, _) => self.saves.current.unwrap_or(0),
            _ => 0,
        };
        if page == Page::Together {
            self.party.start(&mut self.settings);
        }
        *self.page = page;
        *self.list = List::new(choices(**self.mode, page, &self.saves, &self.lobby).len());
        self.list.row = row;
    }

    fn enter(&mut self) {
        self.next.set(if self.play.intro_seen { Mode::World } else { Mode::Mirror });
    }

    fn play(&mut self, slot: usize) -> bool {
        let game = match self.saves.slots[slot] {
            Slot::Empty => Some(save::new_game()),
            Slot::Taken { .. } => save::load(slot),
            Slot::Broken => None,
        };
        let Some(game) = game else { return false };
        self.play.0 = game;
        self.saves.current = Some(slot);
        self.commands.trigger(Opened);
        if self.settings.open {
            self.party.open(&self.play, &mut self.settings);
        }
        self.enter();
        true
    }

    /// The own valley, with the door open.
    fn host(&mut self) -> bool {
        self.settings.open = true;
        match self.saves.newest().or(self.saves.free()) {
            Some(slot) => self.play(slot),
            None => false,
        }
    }

    fn visit(&mut self, id: Id, name: &str) {
        self.tidings.failure = None;
        self.party.visit(id, name, &mut self.settings);
        self.open(Page::Way);
    }
}

/// Takes over what was typed.
fn fill_in(mut desk: Desk, field: Res<Typed>, mut sounds: Sounds) {
    let Some(field) = field.0 else { return };
    let Some(done) = desk.typing.finished() else { return };
    sounds.play(if done.is_some() { "ui_yes" } else { "ui_no" });
    match (field, done) {
        (Field::Name, Some(name)) if !name.is_empty() => desk.settings.name = Some(name),
        (Field::Code, Some(code)) => match lobby::find(&code, &mut desk.settings) {
            Ok(friend) => {
                if let Some(id) = friend.id() {
                    desk.visit(id, &friend.name);
                }
            }
            Err(failure) => desk.tidings.failure = Some(failure),
        },
        _ => {}
    }
}

/// Follows the way into another valley. The mark in the list stays with its row while valleys come and go around it.
fn arrive(mut desk: Desk, sheet: Single<Ref<Sheet>>, mut before: Local<(Page, Vec<Choice>)>) {
    if *desk.page == Page::Way && desk.party.link().is_none() {
        desk.open(Page::Together);
    }
    let now = (*desk.page, choices(**desk.mode, *desk.page, &desk.saves, &desk.lobby));
    if *before == now {
        return;
    }
    fit(&mut desk.list, now.1.len());
    if before.0 == now.0
        && !sheet.is_added()
        && let Some(marked) = before.1.get(desk.list.row)
        && let Some(row) = now.1.iter().position(|choice| choice == marked)
    {
        desk.list.row = row;
    }
    *before = now;
}

/// Which field the letters go to.
#[derive(Resource, Default)]
struct Typed(Option<Field>);

fn choose(controls: Res<Controls>, mut desk: Desk, mut typed: ResMut<Typed>, mut clipboard: ResMut<Clipboard>, player: Single<&Player>, mut exit: MessageWriter<AppExit>, mut sounds: Sounds) {
    if desk.typing.is_on() {
        return;
    }
    let page = *desk.page;
    let all = choices(**desk.mode, page, &desk.saves, &desk.lobby);
    if controls.just_pressed(Control::Back) {
        sounds.play("ui_no");
        match page {
            Page::Main if **desk.mode == Mode::Paused => desk.next.set(Mode::World),
            Page::PutAway(_) => desk.open(Page::Slots),
            Page::Way => {
                desk.party.close();
                desk.open(Page::Together);
            }
            Page::Main => (),
            Page::Together => {
                desk.tidings.failure = None;
                desk.open(Page::Main);
            }
            _ => desk.open(Page::Main),
        }
        return;
    }
    let taken = desk.list.chosen();
    let sideways = controls.just_pressed(Control::Right) as i8 - controls.just_pressed(Control::Left) as i8;
    let Some(&choice) = all.get(taken.unwrap_or(desk.list.row)) else { return };
    if let Choice::Slot(slot) = choice
        && controls.just_pressed(Control::Remove)
        && !matches!(desk.saves.slots[slot], Slot::Empty)
    {
        sounds.play("ui_yes");
        desk.open(Page::PutAway(slot));
        return;
    }
    if taken.is_none() && sideways == 0 {
        return;
    }
    let volume = |steps: u8| if sideways == 0 { (steps + 1) % (STEPS + 1) } else { steps.saturating_add_signed(sideways).min(STEPS) };
    let mut works = true;
    match choice {
        Choice::Master => desk.settings.master = volume(desk.settings.master),
        Choice::Music => desk.settings.music = volume(desk.settings.music),
        Choice::Effects => desk.settings.effects = volume(desk.settings.effects),
        Choice::Ambience => desk.settings.ambience = volume(desk.settings.ambience),
        Choice::Language => {
            let all: Vec<&str> = text::languages().collect();
            let now = all.iter().position(|code| *code == text::spoken()).unwrap_or(0);
            desk.settings.language = Some(all[(now + if sideways < 0 { all.len() - 1 } else { 1 }) % all.len()].into());
        }
        Choice::Fullscreen => desk.settings.fullscreen ^= true,
        Choice::TextSpeed => desk.settings.text_speed = (desk.settings.text_speed + if sideways < 0 { TEXT_SPEEDS.len() - 1 } else { 1 }) % TEXT_SPEEDS.len(),
        Choice::Shake => desk.settings.shake ^= true,
        Choice::Arrow => desk.settings.arrow ^= true,
        _ if taken.is_none() => return,
        Choice::Open(to) => desk.open(to),
        Choice::Resume => desk.enter(),
        Choice::Continue => works = desk.saves.newest().is_some_and(|slot| desk.play(slot)),
        Choice::New => match desk.saves.free() {
            Some(slot) => works = desk.play(slot),
            None => desk.open(Page::Slots),
        },
        Choice::Slot(slot) => works = desk.play(slot),
        Choice::PutAway(slot) => {
            desk.saves.put_away(slot);
            desk.open(Page::Slots);
        }
        Choice::ToTitle if desk.party.is_visiting() => {
            desk.party.leave(&desk.play, player.at);
            go_home(&mut desk.commands, &mut desk.play, &mut desk.saves, &mut desk.next);
        }
        Choice::ToTitle => {
            desk.saves.store(&desk.play);
            desk.party.close();
            desk.next.set(Mode::Title);
        }
        Choice::Host => works = desk.host(),
        Choice::Valley(id) => {
            if let Some(Valley { name, .. }) = desk.lobby.valleys.iter().find(|valley| valley.id == id).cloned() {
                desk.visit(id, &name);
            }
        }
        Choice::Code => {
            typed.0 = Some(Field::Code);
            desk.tidings.failure = None;
            desk.typing.begin("", LONGEST_CODE);
        }
        Choice::Name => {
            typed.0 = Some(Field::Name);
            let name = desk.settings.name();
            desk.typing.begin(&name, LONGEST_NAME);
        }
        Choice::CancelWay => {
            desk.party.close();
            desk.open(Page::Together);
        }
        Choice::LetIn => {
            desk.settings.open = !desk.party.is_open();
            if desk.settings.open { desk.party.open(&desk.play, &mut desk.settings) } else { desk.party.close() }
        }
        Choice::Copy => _ = clipboard.set_text(desk.lobby.code.clone()),
        Choice::Quit => _ = exit.write(AppExit::Success),
    }
    sounds.play(if works { "ui_yes" } else { "ui_no" });
}

/// A valley to visit: whose it is, and what goes on there.
fn show_valley(row: &mut ChildSpawnerCommands, ui: &Ui, valley: &Valley) {
    let (words, color) = match valley.state {
        Door::Looking => (tr!("valley-looking").to_string(), SOFT),
        Door::Closed => (tr!("valley-closed").into(), SOFT),
        Door::Other => (tr!("valley-other").into(), SOFT),
        Door::Open { day, players } => (tr!("valley-open", day = day, players = players), GOLD),
    };
    row.spawn(ui.icon(if valley.near { "bell" } else { "heart" }, 1.75));
    row.spawn(ui.text(tr!("valley-of", name = valley.name.as_str()), 30.0, CREAM));
    row.spawn(spacer());
    row.spawn(ui.text(words, 25.0, color));
}

/// What stands above the rows of the pages about playing together.
fn show_lobby(panel: &mut ChildSpawnerCommands, ui: &Ui, page: Page, lobby: &Lobby, party: &Party, typed: Option<Field>) {
    let mut line = |text: String, size: f32, color: Color| _ = panel.spawn((ui.text(text, size, color), Node { margin: px(6).bottom(), ..default() }));
    match page {
        Page::Together => {
            line(tr!("together.about").into(), 24.0, SOFT);
            if lobby.is_broken {
                line(tr!("no-network").into(), 26.0, GOLD);
            } else if let Some(failure) = &lobby.failure {
                line(failure.words(), 26.0, GOLD);
            }
            if let (Some(text), Some(field)) = (&lobby.typed, typed) {
                line(if field == Field::Code { tr!("type-code").into() } else { tr!("type-name").to_string() }, 26.0, CREAM);
                line(text.clone(), 40.0, GOLD);
            }
        }
        Page::Way => match &lobby.link {
            Some((Link::Waiting, name)) => line(tr!("way-waiting", name = name.as_str()), 28.0, CREAM),
            Some((_, name)) => line(tr!("way-calling", name = name.as_str()), 28.0, CREAM),
            None => {}
        },
        Page::Invite => {
            if lobby.is_visiting || lobby.is_open {
                lobby::show_players(panel, ui, &lobby.name, party.seat(), party);
            }
            let mut line = |text: String, size: f32, color: Color| _ = panel.spawn((ui.text(text, size, color), Node { margin: px(6).bottom(), ..default() }));
            if lobby.is_open {
                line(tr!("your-code").into(), 24.0, SOFT);
                line(lobby.code.clone(), 52.0, GOLD);
                line(tr!("your-code.about").into(), 24.0, SOFT);
            } else if !lobby.is_visiting {
                line(tr!("let-in.about").into(), 24.0, SOFT);
            }
        }
        _ => {}
    }
}

fn ago(kept: SystemTime) -> String {
    match kept.elapsed().map_or(0, |d| d.as_secs()) / 60 {
        0 => tr!("ago-now").into(),
        minutes @ 1..60 => tr!("ago-minutes", count = minutes),
        minutes @ 60..1440 => tr!("ago-hours", count = minutes / 60),
        minutes => tr!("ago-days", count = minutes / 1440),
    }
}

fn show_slot(row: &mut ChildSpawnerCommands, ui: &Ui, saves: &Saves, slot: usize) {
    let mut cell = |width: f32, text: String, color: Color| _ = row.spawn((Node { width: px(width), ..default() }, children![ui.text(text, 29.0, color)]));
    cell(52.0, (slot + 1).to_string(), SOFT);
    match saves.slots[slot] {
        Slot::Empty => cell(500.0, tr!("slot-empty").into(), SOFT),
        Slot::Broken => cell(500.0, tr!("slot-broken").into(), SOFT),
        Slot::Taken { day, coins, level, kept } => {
            cell(130.0, tr!("day", day = day), CREAM);
            cell(170.0, tr!("slot-coins", coins = coins), GOLD);
            cell(150.0, tr!("level", level = level), CREAM);
            row.spawn(spacer());
            row.spawn(ui.text(ago(kept), 25.0, SOFT));
        }
    }
}

fn draw(mut commands: Commands, ui: Ui, lobby: Res<Lobby>, party: Res<Party>, typed: Res<Typed>, mode: Res<State<Mode>>, page: Res<Page>, settings: Res<Settings>, saves: Res<Saves>, sheet: Single<(Entity, Ref<Sheet>)>) {
    if !page.is_changed() && !saves.is_changed() && !settings.is_changed() && !lobby.is_changed() && !sheet.1.is_added() {
        return;
    }
    let title = **mode == Mode::Title;
    commands.entity(sheet.0).despawn_children().with_children(|cover| {
        let main = *page == Page::Main;
        if title && main {
            cover.spawn(Node { position_type: PositionType::Absolute, top: px(60), left: px(90), flex_direction: FlexDirection::Column, ..default() }).with_children(|head| {
                head.spawn((ui.text(NAME, 128.0, CREAM), TextShadow { offset: Vec2::splat(6.0), color: INK }));
                head.spawn((ui.text(tr!("subtitle"), 34.0, GOLD), TextShadow { offset: Vec2::splat(3.0), color: INK }));
            });
        }
        let width = match *page {
            Page::Main => 430.0,
            Page::Settings => 700.0,
            Page::Keys => 860.0,
            Page::Slots => 800.0,
            Page::PutAway(_) => 620.0,
            Page::Together => 860.0,
            Page::Way => 620.0,
            Page::Invite => 720.0,
        };
        let (frame, node) = ui.window(width, 0.0);
        let node = match title {
            true if main => Node { left: px(80), margin: default(), align_self: AlignSelf::Start, top: px(270), ..node },
            true => Node { left: px(80), margin: default(), ..node },
            false => node,
        };
        let node = if *page == Page::Keys { Node { row_gap: px(1), padding: UiRect::axes(px(44), px(24)), ..node } } else { node };
        cover.spawn((frame, node)).with_children(|panel| {
            let heading = match *page {
                Page::Main if title => "",
                Page::Main => tr!("paused"),
                Page::Settings => tr!("settings"),
                Page::Keys => tr!("keys"),
                Page::Slots => tr!("slots"),
                Page::PutAway(_) => tr!("remove"),
                Page::Together | Page::Way | Page::Invite => tr!("together"),
            };
            if !heading.is_empty() {
                panel.spawn((ui.text(heading, 40.0, CREAM), Node { margin: px(8).bottom(), ..default() }));
            }
            show_lobby(panel, &ui, *page, &lobby, &party, typed.0);
            if *page == Page::Keys {
                for key in KEYS {
                    panel.spawn(Node { column_gap: px(16), ..default() }).with_children(|row| {
                        row.spawn((Node { width: px(250), ..default() }, children![ui.text(text::name("key", key), 22.0, GOLD)]));
                        row.spawn((Node { flex_grow: 1.0, flex_basis: px(0), ..default() }, children![ui.text(text::said("key", key, "what"), 22.0, CREAM)]));
                    });
                }
                panel.spawn(ui.text(tr!("key-remapped"), 22.0, CREAM));
            }
            if let Page::PutAway(slot) = *page {
                panel.spawn(Node { align_items: AlignItems::Center, column_gap: px(14), ..default() }).with_children(|row| show_slot(row, &ui, &saves, slot));
                panel.spawn((ui.text(tr!("remove-file"), 25.0, SOFT), Node { margin: px(14).vertical(), ..default() }));
            }
            for (i, choice) in choices(**mode, *page, &saves, &lobby).into_iter().enumerate() {
                if let Choice::Slot(slot) = choice {
                    ui.row(panel, i).with_children(|row| show_slot(row, &ui, &saves, slot));
                    continue;
                }
                if let Choice::Valley(id) = choice {
                    if let Some(valley) = lobby.valleys.iter().find(|valley| valley.id == id) {
                        ui.row(panel, i).with_children(|row| show_valley(row, &ui, valley));
                    }
                    continue;
                }
                let (name, value) = label(*page, choice, &settings, &lobby);
                ui.row(panel, i).with_children(|row| {
                    row.spawn(ui.text(name, 32.0, CREAM));
                    row.spawn(spacer());
                    row.spawn(ui.text(value, 32.0, GOLD));
                });
            }
            let keys = match *page {
                Page::Settings => tr!("keys-settings"),
                Page::Slots => tr!("keys-slots"),
                Page::Main if !title && lobby.is_visiting => tr!("host-saves"),
                Page::Main if !title => tr!("saves-itself"),
                _ => "",
            };
            if !keys.is_empty() {
                panel.spawn((ui.text(keys, 22.0, SOFT), Node { margin: px(10).top(), ..default() }));
            }
        });
    });
}
