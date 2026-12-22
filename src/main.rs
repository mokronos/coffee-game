mod anim;
#[cfg(feature = "dev")]
mod demo;
mod fx;
mod games;
mod guests;
mod hud;
mod interact;
mod menu;
mod player;
mod save;
mod sky;
mod talk;
mod ui;
mod world;

use bevy::{camera::ScalingMode, prelude::*, window::WindowResolution};
use coffee_sim::game::Game;

pub const VIEW: Vec2 = Vec2::new(480.0, 270.0);

/// What the player is doing. The valley stands still in every mode but `World`.
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    #[default]
    Loading,
    World,
    Talk,
    Market,
    Night,
    Pick,
    Wash,
    Roast,
    Brew,
    Pour,
}

#[derive(Resource, Deref, DerefMut)]
pub struct Play(pub Game);

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin {
            primary_window: Some(Window {
                title: "Coffee Game".into(),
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
    .add_systems(PostStartup, |mut next: ResMut<NextState<Mode>>| next.set(Mode::World))
    .add_systems(Update, pass_time.run_if(in_state(Mode::World)))
    .add_plugins((anim::plugin, ui::plugin, fx::plugin, world::plugin, player::plugin, interact::plugin, guests::plugin))
    .add_plugins((hud::plugin, menu::plugin, talk::plugin, sky::plugin, games::plugin, save::plugin));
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
