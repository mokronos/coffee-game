mod anim;
#[cfg(feature = "dev")]
mod demo;
mod latte;
mod shop;

use bevy::{camera::ScalingMode, prelude::*, window::WindowResolution};

pub const VIEW: Vec2 = Vec2::new(480.0, 270.0);

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scene {
    #[default]
    Loading,
    Shop,
    Latte,
}

#[derive(Resource, Default)]
pub struct Wallet(pub u32);

#[derive(Resource)]
pub struct PixelFont(pub Handle<Font>);

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(ImagePlugin::default_nearest())
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Coffee Game".into(),
                    name: Some("coffee-game".into()),
                    resolution: WindowResolution::from((1440, 810)),
                    ..default()
                }),
                ..default()
            }),
    )
    .insert_resource(ClearColor(Color::srgb_u8(0x2b, 0x1a, 0x24)))
    .init_resource::<Wallet>()
    .init_state::<Scene>()
    .add_systems(PreStartup, setup)
    .add_systems(PostStartup, |mut next: ResMut<NextState<Scene>>| next.set(Scene::Shop))
    .add_systems(Update, scale_ui)
    .add_plugins((anim::plugin, shop::plugin, latte::plugin));
    #[cfg(feature = "dev")]
    app.add_plugins(demo::plugin);
    app.run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(PixelFont(assets.load("fonts/Jersey10.ttf")));
    commands.spawn((
        Camera2d,
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: VIEW.x, min_height: VIEW.y },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn scale_ui(window: Single<&Window, Changed<Window>>, mut scale: ResMut<UiScale>) {
    scale.0 = (window.width() / 1440.0).min(window.height() / 810.0);
}

/// Converts top-left based pixel coordinates (as drawn in the art) to world space.
pub fn screen(x: f32, y: f32) -> Vec2 {
    Vec2::new(x - VIEW.x / 2.0, VIEW.y / 2.0 - y)
}
