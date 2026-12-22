//! The first screen, the pause menu and the settings.

use bevy::prelude::*;

use crate::{
    Mode, Play,
    controls::{Control, Controls},
    list::List,
    save,
    settings::{STEPS, Settings, TEXT_SPEEDS},
    sound::Sounds,
    ui::{CREAM, GOLD, INK, SHADE, SOFT, Ui, spacer},
};

pub const NAME: &str = "The Last Stop";

#[derive(Resource, Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Main,
    Settings,
    Keys,
    StartOver,
}

#[derive(Clone, Copy, PartialEq)]
enum Choice {
    Continue,
    New,
    StartOver,
    Resume,
    ToTitle,
    Quit,
    Open(Page),
    Master,
    Music,
    Effects,
    Ambience,
    Fullscreen,
    TextSpeed,
    Shake,
    Guide,
}

#[derive(Component)]
struct Sheet;

const KEYS: [(&str, &str); 12] = [
    ("W A S D or arrows", "walk"),
    ("Shift", "sprint"),
    ("Space", "dash"),
    ("E", "use, pick up, talk"),
    ("Q", "other seed or other piece of furniture"),
    ("B", "furnish the cafe"),
    ("J", "Alma's notebook"),
    ("M", "map"),
    ("Esc", "back, menu"),
    ("Space or left mouse", "the one button of most jobs"),
    ("Mouse", "works in every menu"),
    ("", "Keys follow your system, so remapped keys work here too."),
];

pub fn plugin(app: &mut App) {
    app.init_resource::<Page>();
    for mode in [Mode::Title, Mode::Paused] {
        app.add_systems(OnEnter(mode), open).add_systems(Update, (choose, draw).chain().run_if(in_state(mode)));
    }
}

fn choices(mode: Mode, page: Page) -> Vec<Choice> {
    use Choice::*;
    match page {
        Page::Main if mode == Mode::Paused => vec![Resume, Open(Page::Settings), Open(Page::Keys), ToTitle, Quit],
        Page::Main if save::exists() => vec![Continue, Open(Page::StartOver), Open(Page::Settings), Open(Page::Keys), Quit],
        Page::Main => vec![New, Open(Page::Settings), Open(Page::Keys), Quit],
        Page::Settings => vec![Master, Music, Effects, Ambience, Fullscreen, TextSpeed, Guide, Shake, Open(Page::Main)],
        Page::Keys => vec![Open(Page::Main)],
        Page::StartOver => vec![Open(Page::Main), StartOver],
    }
}

fn open(mut commands: Commands, mode: Res<State<Mode>>, mut page: ResMut<Page>, mut list: ResMut<List>) {
    *page = Page::Main;
    *list = List::new(choices(**mode, Page::Main).len());
    let here = DespawnOnExit(**mode);
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    if **mode == Mode::Paused {
        commands.spawn((here.clone(), whole.clone(), BackgroundColor(SHADE)));
    }
    commands.spawn((here, Sheet, whole));
}

fn label(choice: Choice, settings: &Settings) -> (&'static str, String) {
    let on = |on: bool| if on { "on" } else { "off" }.to_string();
    let volume = |steps: u8| format!("{}{}", "|".repeat(steps as usize), ".".repeat((STEPS - steps) as usize));
    match choice {
        Choice::Continue => ("Continue", String::new()),
        Choice::New => ("Start", String::new()),
        Choice::StartOver => ("Yes, start a new game", String::new()),
        Choice::Resume => ("Back to the valley", String::new()),
        Choice::ToTitle => ("Save and go to the title", String::new()),
        Choice::Quit => ("Quit", String::new()),
        Choice::Open(Page::Main) => ("Back", String::new()),
        Choice::Open(Page::Settings) => ("Settings", String::new()),
        Choice::Open(Page::Keys) => ("Keys", String::new()),
        Choice::Open(Page::StartOver) => ("New game", String::new()),
        Choice::Master => ("Volume", volume(settings.master)),
        Choice::Music => ("Music", volume(settings.music)),
        Choice::Effects => ("Sounds", volume(settings.effects)),
        Choice::Ambience => ("Nature", volume(settings.ambience)),
        Choice::Fullscreen => ("Fullscreen", on(settings.fullscreen)),
        Choice::TextSpeed => ("Text", TEXT_SPEEDS[settings.text_speed.min(TEXT_SPEEDS.len() - 1)].0.into()),
        Choice::Shake => ("Screen shake", on(settings.shake)),
        Choice::Guide => ("Arrow to the next step", on(settings.guide)),
    }
}

fn choose(
    controls: Res<Controls>,
    mode: Res<State<Mode>>,
    mut page: ResMut<Page>,
    mut list: ResMut<List>,
    mut settings: ResMut<Settings>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut exit: MessageWriter<AppExit>,
    mut sounds: Sounds,
) {
    let paused = **mode == Mode::Paused;
    let all = choices(**mode, *page);
    if controls.just_pressed(Control::Back) {
        sounds.play("ui_no");
        if *page != Page::Main {
            *page = Page::Main;
            *list = List::new(choices(**mode, Page::Main).len());
        } else if paused {
            next.set(Mode::World);
        }
        return;
    }
    let taken = list.chosen();
    let sideways = controls.just_pressed(Control::Right) as i8 - controls.just_pressed(Control::Left) as i8;
    let Some(&choice) = all.get(taken.unwrap_or(list.row)) else { return };
    if taken.is_none() && sideways == 0 {
        return;
    }
    let volume = |steps: u8| if sideways == 0 { (steps + 1) % (STEPS + 1) } else { steps.saturating_add_signed(sideways).min(STEPS) };
    match choice {
        Choice::Master => settings.master = volume(settings.master),
        Choice::Music => settings.music = volume(settings.music),
        Choice::Effects => settings.effects = volume(settings.effects),
        Choice::Ambience => settings.ambience = volume(settings.ambience),
        Choice::Fullscreen => settings.fullscreen ^= true,
        Choice::TextSpeed => settings.text_speed = (settings.text_speed + if sideways < 0 { TEXT_SPEEDS.len() - 1 } else { 1 }) % TEXT_SPEEDS.len(),
        Choice::Shake => settings.shake ^= true,
        Choice::Guide => settings.guide ^= true,
        _ if taken.is_none() => return,
        Choice::Open(to) => {
            *page = to;
            *list = List::new(choices(**mode, to).len());
        }
        Choice::Continue | Choice::Resume => next.set(if play.intro_seen { Mode::World } else { Mode::Story }),
        Choice::New => next.set(Mode::Story),
        Choice::StartOver => {
            save::set_aside("save.previous.json");
            play.0 = save::new_game();
            next.set(Mode::Story);
        }
        Choice::ToTitle => {
            save::store(&play);
            next.set(Mode::Title);
        }
        Choice::Quit => {
            if paused {
                save::store(&play);
            }
            exit.write(AppExit::Success);
        }
    }
    sounds.play("ui_yes");
}

fn draw(mut commands: Commands, ui: Ui, mode: Res<State<Mode>>, page: Res<Page>, settings: Res<Settings>, play: Res<Play>, sheet: Single<(Entity, Ref<Sheet>)>) {
    if !page.is_changed() && !settings.is_changed() && !sheet.1.is_added() {
        return;
    }
    let title = **mode == Mode::Title;
    commands.entity(sheet.0).despawn_children().with_children(|cover| {
        if title {
            cover.spawn(Node { position_type: PositionType::Absolute, top: px(70), width: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|head| {
                head.spawn((ui.text(NAME, 128.0, CREAM), TextShadow { offset: Vec2::splat(6.0), color: INK }));
                head.spawn((ui.text("A coffee shop at the end of the line", 32.0, GOLD), TextShadow { offset: Vec2::splat(3.0), color: INK }));
            });
        }
        let main = *page == Page::Main;
        let (width, height) = if main { (480.0, 380.0) } else { (760.0, 560.0) };
        let (frame, node) = ui.window(width, height);
        let node = Node { top: px(if title && main { 350.0 } else if title { 240.0 } else { (810.0 - height) / 2.0 }), ..node };
        cover.spawn((frame, node)).with_children(|panel| {
            let heading = match *page {
                Page::Main if title => "",
                Page::Main => "Taking a break",
                Page::Settings => "Settings",
                Page::Keys => "Keys",
                Page::StartOver => "Start over?",
            };
            if !heading.is_empty() {
                panel.spawn((ui.text(heading, 40.0, CREAM), Node { margin: px(8).bottom(), ..default() }));
            }
            if *page == Page::Keys {
                for (key, what) in KEYS {
                    panel.spawn(Node { column_gap: px(16), ..default() }).with_children(|row| {
                        if !key.is_empty() {
                            row.spawn((Node { width: px(250), ..default() }, children![ui.text(key, 25.0, GOLD)]));
                        }
                        row.spawn(ui.text(what, 25.0, CREAM));
                    });
                }
            }
            if *page == Page::StartOver {
                let day = format!("Your valley has reached day {}. It will be kept in the save folder as save.previous.json.", play.day);
                panel.spawn((ui.text(day, 27.0, SOFT), Node { margin: px(16).bottom(), ..default() }));
            }
            for (i, choice) in choices(**mode, *page).into_iter().enumerate() {
                let (name, value) = label(choice, &settings);
                ui.row(panel, i).with_children(|row| {
                    row.spawn(ui.text(name, 32.0, CREAM));
                    row.spawn(spacer());
                    row.spawn(ui.text(value, 32.0, GOLD));
                });
            }
            if *page == Page::Settings {
                panel.spawn(spacer());
                panel.spawn(ui.text("A/D: change    Esc: back", 22.0, SOFT));
            }
        });
    });
}
