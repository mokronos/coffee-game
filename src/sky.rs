//! Light, weather and small animals.

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};

use coffee_sim::rng::Rng;

use crate::{
    Play,
    anim::{Animation, Sheets},
    fx::Dice,
    player::Player,
    sound::Sounds,
    world::{GLOW_LAYER, Map, place},
};

/// Lamps that shine at the same time: the ones closest to the camera.
const LAMPS: usize = 32;

/// Something that shines at night, with its radius.
#[derive(Component)]
pub struct Lamp(pub f32);

/// Another hour than that of the game, for the title and the story.
#[derive(Resource, Default)]
pub struct Moment(pub Option<f32>);

#[derive(ShaderType, Clone, Debug, PartialEq)]
struct Light {
    ambient: LinearRgba,
    lamps: [Vec4; LAMPS],
    state: Vec4,
}

/// Darkens the picture by multiplying, so colours stay rich at night.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct Daylight {
    #[uniform(0)]
    light: Light,
}

impl Material2d for Daylight {
    fn fragment_shader() -> ShaderRef {
        "shaders/light.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let multiply = BlendComponent { src_factor: BlendFactor::Dst, dst_factor: BlendFactor::Zero, operation: BlendOperation::Add };
        let targets = descriptor.fragment.iter_mut().flat_map(|f| f.targets.iter_mut().flatten());
        targets.for_each(|target| target.blend = Some(BlendState { color: multiply, alpha: BlendComponent::OVER }));
        Ok(())
    }
}

#[derive(Component)]
struct Dusk;
/// The halo of one of the lamps in sight.
#[derive(Component)]
struct Glow(usize);
/// Drifts across the map and starts over.
#[derive(Component)]
struct Drift {
    speed: f32,
    width: f32,
}
#[derive(Component)]
struct Flutter {
    home: Vec2,
    phase: f32,
}
#[derive(Component)]
struct Firefly {
    home: Vec2,
    phase: f32,
}
/// Wanders around its home in short trips.
#[derive(Component)]
pub struct Critter {
    home: Vec2,
    pub at: Vec2,
    to: Vec2,
    rest: f32,
    kind: Kind,
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Hen,
    Duck,
    Bird,
}

impl Critter {
    pub fn is_tame(&self) -> bool {
        self.kind == Kind::Hen
    }

    /// Stays where it is for a while.
    pub fn enjoy(&mut self) {
        self.rest = 5.0;
        self.to = self.at;
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Moment>().add_plugins(Material2dPlugin::<Daylight>::default()).add_systems(PostStartup, spawn).add_systems(Update, (daylight, drift, flutter, blink, wander));
}

fn spawn(mut commands: Commands, sheets: Res<Sheets>, map: Res<Map>, mut dice: ResMut<Dice>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<Daylight>>) {
    let dice = &mut dice.0;
    let light = Light { ambient: LinearRgba::WHITE, lamps: [Vec4::ZERO; LAMPS], state: Vec4::ZERO };
    let whole_map = Transform::from_xyz(map.size.x / 2.0, -map.size.y / 2.0, GLOW_LAYER - 20.0);
    commands.spawn((Dusk, Mesh2d(meshes.add(Rectangle::from_size(map.size + 2000.0))), MeshMaterial2d(materials.add(Daylight { light })), whole_map));
    for slot in 0..LAMPS {
        commands.spawn((Glow(slot), sheets.still("glow", 0), Transform::default()));
    }
    for i in 0..7 {
        let mut sprite = sheets.still("cloud_shadow", 0);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.8);
        let at = Transform::from_xyz(dice.range(0.0, map.size.x), -(230.0 + 250.0 * i as f32), 300.0);
        commands.spawn((sprite, at, Drift { speed: dice.range(6.0, 11.0), width: 260.0 }));
    }
    for i in 0..12 {
        let at = Transform::from_xyz(dice.range(0.0, map.size.x), -(30.0 + 28.0 * i as f32), 310.0);
        commands.spawn((sheets.still("fog", 0), at, Drift { speed: dice.range(3.0, 9.0), width: 220.0 }));
    }
    let anywhere = |dice: &mut Rng, top: f32| Vec2::new(dice.range(60.0, map.size.x - 60.0), dice.range(top, map.size.y - 60.0));
    let meadow = map.areas.iter().find(|a| a.name == "Flower Meadow").map_or(Rect::from_center_size(map.size / 2.0, Vec2::splat(300.0)), |a| a.rect());
    for i in 0..44 {
        // The meadow gets more than its share.
        let home = if i < 14 { Vec2::new(dice.range(meadow.min.x, meadow.max.x), dice.range(meadow.min.y, meadow.max.y)) } else { anywhere(dice, 440.0) };
        let tag = ["blue", "gold", "pink"][i % 3];
        commands.spawn((Flutter { home, phase: dice.range(0.0, 60.0) }, sheets.looping_from("butterfly", tag, dice.unit()), Transform::default()));
    }
    for _ in 0..130 {
        let home = anywhere(dice, 60.0);
        commands.spawn((Firefly { home, phase: dice.range(0.0, 60.0) }, Sprite::from_color(Color::NONE, Vec2::splat(2.0)), Transform::default()));
    }
    for &(name, x, y) in &map.critters {
        let at = Vec2::new(x, y);
        let (kind, sheet, tag) = match name {
            "hen" => (Kind::Hen, "hen", "idle"),
            "duck" => (Kind::Duck, "duck", "swim"),
            _ => (Kind::Bird, "bird", "idle"),
        };
        let critter = Critter { home: at, at, to: at, rest: dice.range(0.0, 5.0), kind };
        commands.spawn((critter, sheets.looping_from(sheet, tag, dice.unit()), Transform::from_translation(place(at))));
    }
}

/// Colour of the daylight by hour: hour, red, green, blue.
const HOURS: [[f32; 4]; 9] = [
    [0.0, 0.24, 0.29, 0.6],
    [5.0, 0.36, 0.38, 0.68],
    [6.4, 1.0, 0.82, 0.74],
    [8.0, 1.0, 1.0, 1.0],
    [16.5, 1.0, 1.0, 1.0],
    [18.0, 1.0, 0.84, 0.64],
    [19.2, 0.86, 0.58, 0.6],
    [20.6, 0.4, 0.4, 0.72],
    [24.0, 0.24, 0.29, 0.6],
];

fn daylight(
    time: Res<Time>,
    play: Res<Play>,
    moment: Res<Moment>,
    camera: Single<&Transform, With<Camera2d>>,
    lamps: Query<(&Lamp, &Transform), Without<Glow>>,
    dusk: Single<&MeshMaterial2d<Daylight>, With<Dusk>>,
    mut materials: ResMut<Assets<Daylight>>,
    mut glows: Query<(&Glow, &mut Sprite, &mut Transform), Without<Camera2d>>,
) {
    let hour = moment.0.unwrap_or(play.hour);
    let rain = if moment.0.is_some() { 0.0 } else { play.rain() };
    let i = HOURS.iter().rposition(|h| h[0] <= hour).unwrap_or(0).min(HOURS.len() - 2);
    let (a, b) = (HOURS[i], HOURS[i + 1]);
    let t = ((hour - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    let mix = |k: usize| a[k] + (b[k] - a[k]) * t;
    let shine = match hour {
        h if h < 7.0 => (7.0 - h).clamp(0.0, 1.0),
        h => ((h - 17.6) / 1.6).clamp(0.0, 1.0),
    };
    let eye = camera.translation.truncate();
    let mut near: Vec<(f32, Vec3)> = if shine > 0.0 {
        lamps.iter().map(|(lamp, at)| (at.translation.truncate().distance(eye) - lamp.0, at.translation.truncate().extend(lamp.0))).collect()
    } else {
        Vec::new()
    };
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let light = Light {
        ambient: Color::srgb(mix(1) * (1.0 - 0.34 * rain), mix(2) * (1.0 - 0.24 * rain), mix(3) * (1.0 - 0.12 * rain)).into(),
        lamps: std::array::from_fn(|i| near.get(i).map_or(Vec4::ZERO, |(_, lamp)| Vec4::new(lamp.x, lamp.y, lamp.z * 1.7, 0.0))),
        // Without lamps nothing flickers.
        state: if shine > 0.0 { Vec4::new(shine, time.elapsed_secs(), 0.0, 0.0) } else { Vec4::ZERO },
    };
    if materials.get(&dusk.0).is_some_and(|m| m.light != light)
        && let Some(mut material) = materials.get_mut(&dusk.0)
    {
        material.light = light;
    }
    for (glow, mut sprite, mut transform) in &mut glows {
        let Some((_, lamp)) = near.get(glow.0) else {
            if sprite.color != Color::NONE {
                sprite.color = Color::NONE;
            }
            continue;
        };
        let flicker = 0.93 + 0.07 * (time.elapsed_secs() * 2.3 + lamp.x).sin();
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.4 * shine * flicker);
        sprite.custom_size = Some(Vec2::splat(lamp.z * 2.0));
        transform.translation = lamp.truncate().extend(GLOW_LAYER);
    }
}

fn drift(time: Res<Time>, map: Res<Map>, mut drifting: Query<(&Drift, &mut Transform)>) {
    for (drift, mut transform) in &mut drifting {
        transform.translation.x += drift.speed * time.delta_secs();
        if transform.translation.x > map.size.x + drift.width {
            transform.translation.x = -drift.width;
        }
    }
}

fn flutter(time: Res<Time>, play: Res<Play>, mut butterflies: Query<(&Flutter, &mut Transform, &mut Visibility)>) {
    for (flutter, mut transform, mut visibility) in &mut butterflies {
        let t = time.elapsed_secs() * 0.5 + flutter.phase;
        let at = flutter.home + Vec2::new((t * 0.9).sin() * 38.0 + (t * 2.3).sin() * 9.0, (t * 0.7).cos() * 24.0);
        transform.translation = place(at) + Vec3::Y * (14.0 + (t * 5.0).sin() * 4.0);
        visibility.set_if_neq(if play.is_daylight() && play.rain() < 0.15 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn blink(time: Res<Time>, play: Res<Play>, moment: Res<Moment>, mut fireflies: Query<(&Firefly, &mut Transform, &mut Sprite, &mut Visibility)>) {
    let night = (moment.0.unwrap_or(play.hour) - 19.0).clamp(0.0, 1.0);
    for (fly, mut transform, mut sprite, mut visibility) in &mut fireflies {
        visibility.set_if_neq(if night > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
        if night == 0.0 {
            continue;
        }
        let t = time.elapsed_secs() * 0.4 + fly.phase;
        let at = fly.home + Vec2::new((t * 0.8).sin() * 30.0, (t * 1.1).cos() * 18.0);
        transform.translation = Vec3::new(at.x, -at.y + 12.0, GLOW_LAYER + 1.0);
        sprite.color = Color::srgba(1.0, 0.95, 0.5, night * (t * 4.0).sin().max(0.0));
    }
}

fn wander(
    time: Res<Time>,
    mut dice: ResMut<Dice>,
    player: Single<&Player>,
    mut sounds: Sounds,
    mut critters: Query<(&mut Critter, &mut Transform, &mut Animation, &mut Sprite)>,
) {
    let dt = time.delta_secs();
    for (mut critter, mut transform, mut animation, mut sprite) in &mut critters {
        let kind = critter.kind;
        // Whoever comes slowly may come close.
        let reach = match (kind, player.velocity.length()) {
            (Kind::Bird, speed) if speed > 95.0 => 40.0,
            (Kind::Bird, speed) if speed > 20.0 => 22.0,
            (Kind::Hen, speed) if speed > 95.0 => 18.0,
            (Kind::Duck, _) if player.sunk > 1.0 => 30.0,
            _ => 0.0,
        };
        let scared = player.at.distance(critter.at) < reach;
        critter.rest -= dt;
        if (critter.rest <= 0.0 || scared) && critter.to.distance(critter.at) < 1.0 {
            let away = if scared { (critter.at - player.at).normalize_or(Vec2::X) * 46.0 } else { Vec2::ZERO };
            let range = if kind == Kind::Bird { Vec2::new(60.0, 30.0) } else { Vec2::new(26.0, 12.0) };
            let hop = Vec2::new(dice.0.range(-1.0, 1.0), dice.0.range(-1.0, 1.0)) * range;
            critter.to = if scared { critter.at + away } else { critter.home + hop };
            critter.rest = dice.0.range(2.0, 8.0);
            match kind {
                Kind::Hen if scared => sounds.play("chicken"),
                Kind::Bird if scared => sounds.play("bird_flap"),
                _ => {}
            }
        }
        let delta = critter.to - critter.at;
        let moving = delta.length() > 1.0;
        let speed = match kind {
            Kind::Hen if scared => 60.0,
            Kind::Hen => 16.0,
            Kind::Duck if scared => 34.0,
            Kind::Duck => 9.0,
            Kind::Bird => 95.0,
        };
        if moving {
            critter.at += delta.normalize() * (speed * dt).min(delta.length());
            sprite.flip_x = delta.x < 0.0;
        }
        animation.play(match kind {
            Kind::Hen => if moving { "walk" } else { "idle" },
            Kind::Duck => "swim",
            Kind::Bird => if moving { "fly" } else { "idle" },
        });
        let lift = if kind == Kind::Bird && moving { (delta.length() * 0.5).min(18.0) } else { 0.0 };
        transform.translation = place(critter.at) + Vec3::Y * lift;
    }
}
