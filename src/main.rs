mod anim;
mod chart;
mod controls;
mod decorate;
#[cfg(feature = "dev")]
mod demo;
mod fx;
mod games;
mod guests;
mod hud;
mod interact;
mod list;
mod menu;
mod notebook;
mod paper;
mod player;
mod save;
mod settings;
mod sky;
mod sound;
mod story;
mod talk;
mod title;
mod ui;
mod world;

use bevy::{camera::ScalingMode, prelude::*, window::WindowResolution};
use coffee_sim::{game::Game, story::Wish};

use talk::{Face, Talk};

pub const VIEW: Vec2 = Vec2::new(480.0, 270.0);

/// What the player is doing. The valley stands still in every mode but `World`.
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    #[default]
    Loading,
    Title,
    Story,
    World,
    Paused,
    Talk,
    /// Alma's notebook.
    Notebook,
    /// The big map.
    Chart,
    Market,
    Board,
    Night,
    Decorate,
    Pick,
    Wash,
    Roast,
    /// The coffee bench, and its tools from close up.
    Bench,
    Grind,
    Lever,
    Sand,
    Drip,
    Steam,
    Toss,
    Pour,
    /// Choosing a cup, then shaping it.
    Potter,
    Throw,
    /// Choosing furniture, then hammering it together.
    Carpenter,
    Hammer,
}

#[derive(Resource, Deref, DerefMut)]
pub struct Play(pub Game);

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin {
            primary_window: Some(Window {
                title: title::NAME.into(),
                name: Some("coffee-game".into()),
                resolution: WindowResolution::from((1440, 810)),
                ..default()
            }),
            ..default()
        }),
    )
    .insert_resource(ClearColor(Color::srgb_u8(0x1d, 0x3b, 0x34)))
    .insert_resource(Play(save::load()))
    .init_state::<Mode>()
    .add_systems(PreStartup, setup)
    .add_systems(PostStartup, |mut next: ResMut<NextState<Mode>>| next.set(Mode::Title))
    .add_systems(Update, pass_time.run_if(in_state(Mode::World)))
    .add_plugins((anim::plugin, ui::plugin, fx::plugin, world::plugin, player::plugin, interact::plugin, guests::plugin))
    .add_plugins((hud::plugin, menu::plugin, talk::plugin, sky::plugin, games::plugin, save::plugin))
    .add_plugins((controls::plugin, list::plugin, settings::plugin, sound::plugin, title::plugin, story::plugin, notebook::plugin, chart::plugin, decorate::plugin))
    .add_systems(Update, fulfil.run_if(in_state(Mode::World)));
    #[cfg(feature = "dev")]
    app.add_plugins(demo::plugin);
    app.run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: VIEW.x, min_height: VIEW.y },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Real seconds that a game hour lasts.
const HOUR_SECONDS: f32 = 42.0;

fn pass_time(time: Res<Time>, mut play: ResMut<Play>) {
    play.pass(time.delta_secs() / HOUR_SECONDS);
}

/// Ticks off Alma's list and says so.
fn fulfil(mut commands: Commands, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>, mut sounds: sound::Sounds) {
    if !Wish::ALL.into_iter().any(|w| !play.granted.contains(&w) && play.progress(w) >= w.goal()) {
        return;
    }
    let Some(wish) = play.grant() else { return };
    let count = play.granted.len();
    sounds.play("wish");
    commands.insert_resource(Talk {
        face: Face::Thing("wish".into()),
        name: wish.name().into(),
        role: format!("Alma's list, {count} of {}", Wish::ALL.len()),
        hearts: None,
        page: None,
        text: format!("{} Up in the forest, a stone begins to glow.", wish.granted()),
    });
    next.set(Mode::Talk);
}
