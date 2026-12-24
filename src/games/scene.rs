//! Tools for scenes that fill the screen. Places in them are pixels of a 480 by 270 picture, counted from its upper left corner.

use bevy::{
    asset::RenderAssetUsages,
    ecs::system::SystemParam,
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
    window::PrimaryWindow,
};

use crate::{
    Eye, Mode, VIEW,
    controls::{Control, Controls},
    ui::{CREAM, INK, Ui, set_text},
};

/// From a place in the picture to one relative to the middle of the camera.
pub fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x - VIEW.x / 2.0, VIEW.y / 2.0 - y, z)
}

/// Turns something clockwise.
pub fn turned(degrees: f32) -> Quat {
    Quat::from_rotation_z(-degrees.to_radians())
}

pub fn rect(color: Color, x: f32, y: f32, width: f32, height: f32, z: f32) -> impl Bundle {
    (Sprite::from_color(color, Vec2::new(width, height)), Anchor::TOP_LEFT, at(x, y, z))
}

/// Fits a rectangle between two heights, for liquids that rise.
pub fn fit(transform: &mut Transform, sprite: &mut Sprite, x: f32, top: f32, width: f32, bottom: f32) {
    transform.translation = at(x.round(), top.round(), transform.translation.z).translation;
    sprite.custom_size = Some(Vec2::new(width.round(), (bottom.round() - top.round()).max(0.0)));
}

/// A part of the picture as the interface sees it, which draws three times finer.
pub fn node(x: f32, y: f32, width: f32, height: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(x * 3.0), top: px(y * 3.0), width: px(width * 3.0), height: px(height * 3.0), ..default() }
}

/// Holds everything written over a scene and stays on top of the picture in every window shape.
pub fn stage<'a>(commands: &'a mut Commands, mode: Mode) -> EntityCommands<'a> {
    let whole = Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        top: percent(50),
        margin: UiRect { left: px(-720), top: px(-405), ..default() },
        width: px(1440),
        height: px(810),
        ..default()
    };
    commands.spawn((DespawnOnExit(mode), whole))
}

/// The line at the lower edge that names the keys, and above it something you notice.
#[derive(Component)]
pub struct Remark(f32);

pub fn footer(stage: &mut ChildSpawnerCommands, ui: &Ui, keys: &str) {
    let line = Node { position_type: PositionType::Absolute, bottom: px(12), width: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(8), ..default() };
    stage.spawn(line).with_children(|line| {
        let padding = Node { padding: UiRect::axes(px(14), px(4)), ..default() };
        line.spawn((padding.clone(), BackgroundColor(Color::NONE))).with_child((Remark(0.0), ui.text("", 30.0, CREAM)));
        line.spawn((padding, BackgroundColor(INK.with_alpha(0.8)))).with_child(ui.text(keys, 22.0, CREAM));
    });
}

#[derive(SystemParam)]
pub struct Remarks<'w, 's> {
    line: Query<'w, 's, (&'static mut Remark, &'static mut Text, &'static ChildOf)>,
    behind: Query<'w, 's, &'static mut BackgroundColor>,
}

impl Remarks<'_, '_> {
    pub fn say(&mut self, text: &str) {
        for (mut remark, mut line, parent) in &mut self.line {
            remark.0 = 3.5;
            set_text(&mut line, text);
            if let Ok(mut behind) = self.behind.get_mut(parent.parent()) {
                behind.0 = INK.with_alpha(0.8);
            }
        }
    }
}

pub fn forget(time: Res<Time>, mut line: Query<(&mut Remark, &mut Text, &ChildOf)>, mut behind: Query<&mut BackgroundColor>) {
    for (mut remark, mut text, parent) in &mut line {
        remark.0 -= time.delta_secs();
        if remark.0 < 0.0 {
            set_text(&mut text, "");
            if let Ok(mut behind) = behind.get_mut(parent.parent()) {
                behind.set_if_neq(BackgroundColor(Color::NONE));
            }
        }
    }
}

/// Keys and mouse of a scene.
#[derive(SystemParam)]
pub struct Hands<'w, 's> {
    pub mouse: Res<'w, ButtonInput<MouseButton>>,
    pub keys: Res<'w, Controls>,
    motion: Res<'w, AccumulatedMouseMotion>,
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    camera: Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<Eye>>,
}

impl Hands<'_, '_> {
    pub fn held(&self) -> bool {
        self.mouse.pressed(MouseButton::Left) || self.keys.pressed(Control::Space)
    }

    pub fn pressed(&self) -> bool {
        self.mouse.just_pressed(MouseButton::Left) || self.keys.just_pressed(Control::Space)
    }

    pub fn clicked(&self) -> bool {
        self.mouse.just_pressed(MouseButton::Left)
    }

    /// The other mouse button, or the key to pour with.
    pub fn second(&self) -> bool {
        self.mouse.pressed(MouseButton::Right) || self.keys.pressed(Control::Up)
    }

    pub fn moved(&self) -> bool {
        self.motion.delta != Vec2::ZERO
    }

    /// Where the mouse is in the picture.
    pub fn pointer(&self) -> Option<Vec2> {
        let (camera, view) = *self.camera;
        let world = camera.viewport_to_world_2d(view, self.window.cursor_position()?).ok()?;
        let local = world - view.translation().truncate();
        Some(Vec2::new(local.x + VIEW.x / 2.0, VIEW.y / 2.0 - local.y))
    }

    /// Left and right, up and down keys as -1 to 1.
    pub fn arrows(&self) -> Vec2 {
        let axis = |minus, plus| self.keys.pressed(plus) as i8 as f32 - self.keys.pressed(minus) as i8 as f32;
        Vec2::new(axis(Control::Left, Control::Right), axis(Control::Up, Control::Down))
    }

    /// Sideways steps of a dial or a page.
    pub fn sideways(&self) -> i32 {
        self.keys.just_pressed(Control::Right) as i32 - self.keys.just_pressed(Control::Left) as i32
    }

    /// Where effects have to start to show up at this place of the picture.
    pub fn over(&self, x: f32, y: f32) -> Vec2 {
        let eye = self.camera.1.translation();
        Vec2::new(eye.x + x - VIEW.x / 2.0, -eye.y + y - VIEW.y / 2.0)
    }
}

pub fn canvas(images: &mut Assets<Image>, width: usize, height: usize) -> Handle<Image> {
    let size = Extent3d { width: width as u32, height: height as u32, depth_or_array_layers: 1 };
    images.add(Image::new(size, TextureDimension::D2, vec![0; width * height * 4], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default()))
}

pub fn paint(images: &mut Assets<Image>, canvas: &Handle<Image>, mut color: impl FnMut(usize, usize) -> [u8; 4]) {
    let Some(mut image) = images.get_mut(canvas) else { return };
    let width = image.width() as usize;
    let Some(data) = image.data.as_mut() else { return };
    for (i, pixel) in data.chunks_exact_mut(4).enumerate() {
        pixel.copy_from_slice(&color(i % width, i / width));
    }
}

/// Lets a mini game draw its own picture.
pub fn draw(images: &mut Assets<Image>, canvas: &Handle<Image>, picture: impl FnOnce(&mut [u8])) {
    if let Some(mut image) = images.get_mut(canvas)
        && let Some(data) = image.data.as_mut()
    {
        picture(data);
    }
}

/// The same scattered number between 0 and 1 for the same place.
pub fn grain(x: usize, y: usize) -> f32 {
    let mixed = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    (mixed ^ (mixed >> 16)) as f32 / u32::MAX as f32
}

pub fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 4] {
    let t = t.clamp(0.0, 1.0);
    let part = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8;
    [part(0), part(1), part(2), 0xff]
}
