//! The hands-on steps from cherry to cup. While one runs, the valley waits.

mod bench;
mod build;
mod forge;
mod pack;
mod pick;
mod roast;
pub mod scene;
mod throw;
mod wash;

pub use bench::CLOSE;
#[cfg(feature = "dev")]
pub use bench::{Autopilot, Bench, PouringHand, Tool};
pub use build::portrait;
pub use forge::Smithing;
#[cfg(feature = "dev")]
pub use pack::Unpacked;
#[cfg(feature = "dev")]
pub use pick::Picking;

use bevy::{ecs::system::SystemParam, prelude::*};
use crate::{
    Mode,
    controls::{Control, Controls, YES},
    fx::FxLayer,
    player::Focus,
    sound::Sounds,
    ui::{CREAM, SOFT, Ui, star_count, stars},
};

/// Which bush is being picked.
#[derive(Resource, Clone, Copy)]
pub enum Job {
    Field(usize),
    Wild(usize),
}

pub const OVERLAY_LAYER: f32 = 700.0;

/// A full-screen scene in front of the camera.
#[derive(Component)]
pub struct Overlay;

/// How it went. The stars ring one after the other.
#[derive(Component)]
pub struct Outcome {
    stars: usize,
    rung: usize,
    time: f32,
}

pub fn plugin(app: &mut App) {
    app.add_plugins((pick::plugin, wash::plugin, roast::plugin, bench::plugin, throw::plugin, build::plugin, forge::plugin, pack::plugin)).add_systems(Update, (ring, leave)).add_systems(
        OnEnter(Mode::World),
        |mut focus: ResMut<Focus>, mut layer: ResMut<FxLayer>| {
            focus.on = None;
            layer.0 = 0.0;
        },
    );
    for mode in [Mode::Pick, Mode::Throw, Mode::Hammer, Mode::Forge, Mode::Pack, Mode::Bench, Mode::Skills].into_iter().chain(CLOSE) {
        app.add_systems(OnEnter(mode), cover);
    }
}

fn cover(mut focus: ResMut<Focus>, mut layer: ResMut<FxLayer>) {
    focus.on = None;
    focus.reset_zoom();
    layer.0 = OVERLAY_LAYER + 20.0;
}

/// When somebody stepped up to a machine. Its scene opens once the camera has come close.
#[derive(Resource)]
struct Approach(f32);

fn approach(commands: &mut Commands, time: &Time, focus: &mut Focus, at: Vec2) {
    focus.close_up(at);
    commands.insert_resource(Approach(time.elapsed_secs()));
}

fn has_arrived(time: Res<Time>, approach: Option<Res<Approach>>, overlays: Query<(), With<Overlay>>) -> bool {
    overlays.is_empty() && approach.is_some_and(|begun| time.elapsed_secs() - begun.0 > 0.45)
}

/// The one button of every mini game: left mouse or space.
#[derive(SystemParam)]
struct Button<'w> {
    mouse: Res<'w, ButtonInput<MouseButton>>,
    controls: Res<'w, Controls>,
}

impl Button<'_> {
    fn pressed(&self) -> bool {
        self.mouse.just_pressed(MouseButton::Left) || self.controls.just_pressed(Control::Space)
    }
}

pub fn open_overlay<'a>(commands: &'a mut Commands, camera: Entity, mode: Mode) -> EntityCommands<'a> {
    let backdrop = Sprite::from_color(Color::srgb_u8(0x1f, 0x2a, 0x2c), Vec2::splat(4000.0));
    commands.spawn((Overlay, DespawnOnExit(mode), ChildOf(camera), backdrop, Transform::from_xyz(0.0, 0.0, OVERLAY_LAYER)))
}

/// Shows how it went. E then returns to the valley.
fn outcome(commands: &mut Commands, ui: &Ui, mode: Mode, icon: Option<&str>, title: &str, quality: f32, detail: &str) {
    let cover = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(88), align_items: AlignItems::Center, justify_content: JustifyContent::Center, padding: UiRect::horizontal(px(40)), ..default() };
    commands.spawn((Outcome { stars: star_count(quality), rung: 0, time: 0.0 }, DespawnOnExit(mode), cover, GlobalZIndex(5))).with_children(|cover| {
        let panel = Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(10), padding: UiRect::axes(px(56), px(38)), max_width: px(840), ..default() };
        cover.spawn((ui.frame(false), panel)).with_children(|panel| {
            if let Some(icon) = icon {
                panel.spawn(ui.icon(icon, 5.0));
            }
            panel.spawn((ui.text(title, 44.0, CREAM), TextLayout::justify(Justify::Center)));
            stars(panel, ui, quality, 3.0);
            panel.spawn((ui.text(detail, 26.0, SOFT), TextLayout::justify(Justify::Center), Node { max_width: px(620), ..default() }));
            panel.spawn(ui.text("E: continue", 24.0, CREAM));
        });
    });
}

fn ring(time: Res<Time>, outcome: Option<Single<&mut Outcome>>, mut sounds: Sounds) {
    let Some(mut outcome) = outcome else { return };
    outcome.time += time.delta_secs();
    if outcome.rung < outcome.stars && outcome.time > 0.25 + 0.17 * outcome.rung as f32 {
        sounds.play(["star1", "star2", "star3", "star4", "star5"][outcome.rung]);
        outcome.rung += 1;
    }
}

fn leave(controls: Res<Controls>, outcome: Option<Single<&Outcome>>, mut next: ResMut<NextState<Mode>>) {
    // Somebody still busy with the game must not close its result by accident.
    let go_on = controls.any_just_pressed(YES) || controls.just_pressed(Control::Back);
    if go_on && outcome.is_some_and(|o| o.time > 0.9) {
        next.set(Mode::World);
    }
}
