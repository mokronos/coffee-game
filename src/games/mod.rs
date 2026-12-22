//! The hands-on steps from cherry to cup. While one runs, the valley waits.

mod brew;
mod build;
mod pick;
pub mod pour;
mod roast;
mod throw;
mod wash;

pub use build::portrait;

use bevy::{ecs::system::SystemParam, prelude::*};
use coffee_sim::{
    beans::{RoastLevel, Variety},
    guests::{Coffee, Drink},
    latte::Star,
};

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

/// The coffee being made right now.
#[derive(Resource)]
pub struct Making {
    pub drink: Drink,
    pub variety: Variety,
    pub roast: RoastLevel,
    pub beans: f32,
    pub shot: f32,
}

impl Making {
    pub fn coffee(&self, art: Star) -> Coffee {
        Coffee { drink: self.drink, variety: self.variety, roast: self.roast, beans: self.beans, shot: self.shot, art }
    }

    pub fn quality(&self, art: Star) -> f32 {
        match self.drink {
            Drink::Espresso => 0.45 * self.beans + 0.55 * self.shot,
            Drink::Latte => 0.35 * self.beans + 0.35 * self.shot + 0.3 * art as u8 as f32 / 4.0,
        }
    }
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
    app.add_plugins((pick::plugin, wash::plugin, roast::plugin, brew::plugin, pour::plugin, throw::plugin, build::plugin)).add_systems(Update, (ring, leave)).add_systems(
        OnEnter(Mode::World),
        |mut focus: ResMut<Focus>, mut layer: ResMut<FxLayer>| {
            focus.on = None;
            layer.0 = 0.0;
        },
    );
    for mode in [Mode::Pick, Mode::Pour, Mode::Throw, Mode::Hammer] {
        app.add_systems(OnEnter(mode), |mut focus: ResMut<Focus>, mut layer: ResMut<FxLayer>| {
            focus.on = None;
            focus.reset_zoom();
            layer.0 = OVERLAY_LAYER + 20.0;
        });
    }
}

/// The one button of every mini game: left mouse or space.
#[derive(SystemParam)]
struct Button<'w> {
    mouse: Res<'w, ButtonInput<MouseButton>>,
    controls: Res<'w, Controls>,
}

impl Button<'_> {
    fn held(&self) -> bool {
        self.mouse.pressed(MouseButton::Left) || self.controls.pressed(Control::Space)
    }

    fn pressed(&self) -> bool {
        self.mouse.just_pressed(MouseButton::Left) || self.controls.just_pressed(Control::Space)
    }

    fn released(&self) -> bool {
        self.mouse.just_released(MouseButton::Left) || self.controls.just_released(Control::Space)
    }
}

fn open_overlay<'a>(commands: &'a mut Commands, camera: Entity, mode: Mode) -> EntityCommands<'a> {
    let backdrop = Sprite::from_color(Color::srgb_u8(0x1f, 0x2a, 0x2c), Vec2::splat(4000.0));
    commands.spawn((Overlay, DespawnOnExit(mode), ChildOf(camera), backdrop, Transform::from_xyz(0.0, 0.0, OVERLAY_LAYER)))
}

/// Shows how it went. E then returns to the valley.
fn outcome(commands: &mut Commands, ui: &Ui, mode: Mode, title: &str, quality: f32, detail: &str) {
    // Never hide the latte art behind its own praise.
    let side = if mode == Mode::Pour { JustifyContent::Start } else { JustifyContent::Center };
    let cover = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(88), align_items: AlignItems::Center, justify_content: side, padding: UiRect::horizontal(px(40)), ..default() };
    commands.spawn((Outcome { stars: star_count(quality), rung: 0, time: 0.0 }, DespawnOnExit(mode), cover, GlobalZIndex(5))).with_children(|cover| {
        let panel = Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(10), padding: UiRect::axes(px(56), px(38)), ..default() };
        cover.spawn((ui.frame(false), panel)).with_children(|panel| {
            panel.spawn(ui.text(title, 44.0, CREAM));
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
