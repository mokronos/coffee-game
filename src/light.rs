//! The sun, the lamps and the shadows of everything that stands in the valley.
//!
//! Every sheet of the valley has a relief next to it (`art/relief.py`) that says where each pixel faces and how high it is.
//! Two more cameras draw it: one sees the reliefs from where the player looks, one sees them stretched over the ground, away from the sun.
//! `shaders/light.wesl` puts both together and multiplies the light onto the finished picture.

use bevy::{
    asset::RenderAssetUsages,
    camera::{CameraUpdateSystems, RenderTarget, ScalingMode, visibility::{RenderLayers, VisibilitySystems}},
    image::ImageLoaderSettings,
    mesh::MeshVertexBufferLayoutRef,
    platform::collections::HashMap,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError, TextureFormat,
    },
    shader::ShaderRef,
    sprite::Anchor,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
};

use crate::{
    Eye, Mode, Play,
    anim::Sheets,
    player::Player,
    wardrobe::Wardrobe,
    weather::Air,
    world::{GLOW_LAYER, Map},
};

/// Lamps that shine at the same time: the ones closest to the camera.
const LAMPS: usize = 32;
/// Pixels of the light for every pixel of the map.
const FINE: f32 = 2.0;
/// How far out of sight things may stand and still throw a shadow into the picture.
const REACH: Vec2 = Vec2::new(300.0, 170.0);
/// How far the camera moves before anybody looks again what is near.
const STRIDE: f32 = 24.0;
const RELIEFS: RenderLayers = RenderLayers::layer(1);
const SHADOWS: RenderLayers = RenderLayers::layer(2);
/// Above everything in the valley, below what floats over it to be read.
const LIGHT_LAYER: f32 = 380.0;

/// Something that shines at night.
#[derive(Component, Clone, Copy)]
pub struct Lamp {
    pub radius: f32,
    /// Above the place where it stands.
    pub height: f32,
}

/// Another hour than that of the game, for the title and the story.
#[derive(Resource, Default)]
pub struct Moment(pub Option<f32>);

#[derive(ShaderType, Clone, Copy, Debug, PartialEq, Default)]
struct Shine {
    sky: Vec4,
    /// Its colour, and how strong the northern lights are.
    sun: Vec4,
    /// Towards the sun for every pixel upwards: east and south. Then how strong the lamps are, and the time.
    slant: Vec4,
    /// Left, top, width and height of what each of the two pictures shows.
    sight: Vec4,
    ground: Vec4,
    /// East, south, radius and height.
    lamps: [Vec4; LAMPS],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct Daylight {
    #[uniform(0)]
    shine: Shine,
    #[texture(1)]
    relief: Handle<Image>,
    #[texture(2)]
    shadows: Handle<Image>,
}

impl Material2d for Daylight {
    fn fragment_shader() -> ShaderRef {
        "shaders/light.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    /// Light of one half leaves a colour as it is, so there is room to make it brighter.
    fn specialize(_: &Material2dPipeline, descriptor: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: Material2dKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let multiply = BlendComponent { src_factor: BlendFactor::Dst, dst_factor: BlendFactor::Src, operation: BlendOperation::Add };
        let targets = descriptor.fragment.iter_mut().flat_map(|f| f.targets.iter_mut().flatten());
        targets.for_each(|target| target.blend = Some(BlendState { color: multiply, alpha: BlendComponent::OVER }));
        Ok(())
    }
}

/// What the light has to know about a sprite.
#[derive(Component, Clone)]
struct Relief {
    image: Handle<Image>,
    flat: bool,
    foot: f32,
}

/// The reliefs by the picture they belong to.
#[derive(Resource)]
struct Reliefs(HashMap<AssetId<Image>, Relief>);

/// Close enough to matter, so it has companions that show its relief.
#[derive(Component)]
struct Shaded;
/// The relief of its parent.
#[derive(Component)]
struct Shape;
/// The shadow of its parent, which stands this far above the lower edge of its picture.
#[derive(Component)]
struct Shadow(f32);
#[derive(Component)]
struct Dusk;
/// The halo of one of the lamps in sight.
#[derive(Component)]
struct Glow(usize);
#[derive(Component)]
enum Watcher {
    Sight,
    Ground,
}

/// Where the sun or the moon stands, and how bright it is.
#[derive(Resource, Clone, Copy, PartialEq, Default)]
struct Sun {
    slant: Vec2,
    colour: Vec3,
    sky: Vec3,
    lamps: f32,
    lights: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Moment>()
        .init_resource::<Sun>()
        .add_plugins(Material2dPlugin::<Daylight>::default())
        .add_systems(Startup, load)
        .add_systems(PostStartup, spawn)
        .add_systems(Update, (rise, rest.run_if(state_changed::<Mode>)))
        // Bevy prepares sprites in PostUpdate, and none may vanish while it does.
        .add_systems(Last, (recognise, attend).chain())
        .add_systems(PostUpdate, (watch, shine).chain().before(CameraUpdateSystems).before(TransformSystems::Propagate))
        .add_systems(PostUpdate, (copy, cast).chain().after(TransformSystems::Propagate).after(crate::anim::animate).before(VisibilitySystems::CheckVisibility));
}

fn relief(assets: &AssetServer, name: &str) -> Handle<Image> {
    let settings = |settings: &mut ImageLoaderSettings| {
        settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
        settings.is_srgb = false;
    };
    assets.load_builder().with_settings(settings).load(format!("relief/{name}.png"))
}

fn load(mut commands: Commands, assets: Res<AssetServer>, sheets: Res<Sheets>, wardrobe: Res<Wardrobe>) {
    let index: HashMap<String, (bool, f32)> = serde_json::from_str(include_str!("../assets/relief/index.json")).expect("the generated index is valid");
    let friends = wardrobe.of_friends().filter_map(|(name, picture, image)| index.get(name).map(|&(flat, foot)| (picture.id(), Relief { image, flat, foot })));
    let reliefs = index.iter().map(|(name, &(flat, foot))| (sheets.image(name).id(), Relief { image: wardrobe.relief(name).unwrap_or_else(|| relief(&assets, name)), flat, foot }));
    commands.insert_resource(Reliefs(friends.chain(reliefs).collect()));
}

fn spawn(
    mut commands: Commands,
    assets: Res<AssetServer>,
    sheets: Res<Sheets>,
    map: Res<Map>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Daylight>>,
) {
    let middle = Vec2::new(map.size.x, -map.size.y) / 2.0;
    commands.spawn((Sprite::from_image(relief(&assets, "ground")), RELIEFS, Transform::from_translation(middle.extend(0.0))));
    let mut watch = |watcher: Watcher, layer: RenderLayers, order: isize, clear: Color| {
        let picture = images.add(Image::new_target_texture(16, 16, TextureFormat::Rgba8Unorm, None));
        commands.spawn((
            watcher,
            Camera2d,
            Camera { order, clear_color: ClearColorConfig::Custom(clear), ..default() },
            RenderTarget::from(picture.clone()),
            Msaa::Off,
            Projection::Orthographic(OrthographicProjection::default_2d()),
            layer,
        ));
        picture
    };
    let level = Color::linear_rgb(0.5, 0.857, 0.0);
    let relief = watch(Watcher::Sight, RELIEFS, -2, level);
    let shadows = watch(Watcher::Ground, SHADOWS, -1, level);
    let daylight = materials.add(Daylight { shine: default(), relief, shadows });
    commands.spawn((Dusk, Mesh2d(meshes.add(Rectangle::from_size(map.size + 2000.0))), MeshMaterial2d(daylight), Transform::from_translation(middle.extend(LIGHT_LAYER))));
    for slot in 0..LAMPS {
        commands.spawn((Glow(slot), sheets.still("glow", 0), Transform::default()));
    }
}

fn recognise(mut commands: Commands, reliefs: Res<Reliefs>, sprites: Query<(Entity, &Sprite), (Added<Sprite>, Without<Shape>, Without<Shadow>)>) {
    for (entity, sprite) in &sprites {
        if let Some(relief) = reliefs.0.get(&sprite.image.id()) {
            commands.entity(entity).insert(relief.clone());
        }
    }
}

/// Gives everything around the camera its companions, and takes them away again once it is far behind.
fn attend(
    mut commands: Commands,
    time: Res<Time<Real>>,
    eye: Single<(&Transform, &Projection), With<Eye>>,
    mut last: Local<Option<(Vec2, f32)>>,
    new: Query<(), Added<Relief>>,
    things: Query<(Entity, &Relief, &Sprite, &Anchor, &Transform, Option<&Children>, Has<Shaded>)>,
    companions: Query<(), Or<(With<Shape>, With<Shadow>)>>,
) {
    let (eye, Projection::Orthographic(view)) = *eye else { return };
    let at = eye.translation.truncate();
    let now = time.elapsed_secs();
    if new.is_empty() && last.is_some_and(|(there, then)| there.distance(at) < STRIDE && now - then < 0.4) {
        return;
    }
    *last = Some((at, now));
    let near = view.area.size() / 2.0 + REACH + STRIDE * 2.0;
    for (entity, relief, sprite, anchor, transform, children, shaded) in &things {
        let far = ((transform.translation.truncate() - at).abs() - near).max_element();
        if far < 0.0 && !shaded {
            let picture = Sprite { image: relief.image.clone(), color: Color::WHITE, ..sprite.clone() };
            commands.entity(entity).insert(Shaded).with_children(|parent| {
                parent.spawn((Shape, picture.clone(), *anchor, RELIEFS));
                if !relief.flat {
                    parent.spawn((Shadow(relief.foot), picture, *anchor, SHADOWS));
                }
            });
        } else if far > STRIDE * 2.0 && shaded {
            commands.entity(entity).remove::<Shaded>();
            children.into_iter().flatten().filter(|child| companions.contains(**child)).for_each(|child| commands.entity(*child).despawn());
        }
    }
}

type Changes = (With<Shaded>, Changed<Sprite>);

/// The companions show the same frame.
fn copy(reliefs: Res<Reliefs>, shaded: Query<(&Sprite, &Children), Changes>, mut companions: Query<&mut Sprite, (Or<(With<Shape>, With<Shadow>)>, Without<Shaded>)>) {
    for (sprite, children) in &shaded {
        let Some(relief) = reliefs.0.get(&sprite.image.id()) else { continue };
        let mut companions = companions.iter_many_mut(children);
        while let Some(companion) = companions.fetch_next() {
            let Ok(mut companion) = companion else { continue };
            if companion.image != relief.image {
                companion.image = relief.image.clone();
            }
            companion.texture_atlas.clone_from(&sprite.texture_atlas);
            companion.flip_x = sprite.flip_x;
            companion.custom_size = sprite.custom_size;
        }
    }
}

/// Lays the shadows on the ground.
fn cast(sun: Res<Sun>, bodies: Query<Ref<GlobalTransform>, With<Shaded>>, mut shadows: Query<(&Shadow, &ChildOf, &mut GlobalTransform), Without<Shaded>>) {
    for (shadow, parent, mut transform) in &mut shadows {
        let Ok(body) = bodies.get(parent.parent()) else { continue };
        if !sun.is_changed() && !body.is_changed() && !transform.is_added() {
            continue;
        }
        let mut lying = body.affine();
        let up = Vec3::new(-sun.slant.x, sun.slant.y, 0.0);
        lying.translation += (Vec3A::Y - Vec3A::from(up)) * shadow.0;
        lying.matrix3.y_axis = Vec3A::from(up) * lying.matrix3.y_axis.length();
        *transform = lying.into();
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
const SUNRISE: f32 = 5.4;
const SUNSET: f32 = 20.0;
/// Where the light from the window comes from.
const INDOORS: Vec2 = Vec2::new(-0.5, 0.7);
const MOON: Vec2 = Vec2::new(-0.8, 0.7);

fn rise(play: Res<Play>, moment: Res<Moment>, air: Res<Air>, map: Res<Map>, player: Single<&Player>, mut sun: ResMut<Sun>) {
    let hour = moment.0.unwrap_or(play.hour);
    let weather = &air.sky;
    let grey = weather.cloud.max(weather.fog);
    let i = HOURS.iter().rposition(|h| h[0] <= hour).unwrap_or(0).min(HOURS.len() - 2);
    let (a, b) = (HOURS[i], HOURS[i + 1]);
    let t = ((hour - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    let whole = Color::srgb(a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t).to_linear().to_vec3();

    let day = (hour - SUNRISE) / (SUNSET - SUNRISE);
    let up = (day.min(1.0 - day) * 9.0).clamp(0.0, 1.0);
    // The shadows move in small steps, and only those need work.
    let way = std::f32::consts::PI * (day.clamp(0.04, 0.96) * 400.0).round() / 400.0;
    let (slant, warmth, share) = if up > 0.0 { (Vec2::new(1.75 * way.cos(), 0.5 + 0.35 * way.cos().abs()), Vec3::new(1.3, 1.06, 0.66), 0.62 * up) } else { (MOON, Vec3::new(0.8, 1.0, 1.25), 0.42) };
    let share = share * (1.0 - grey);
    let warm = Vec3::new(0.3, 0.04, -0.28) * weather.heat + Vec3::new(0.14, 0.05, -0.12) * weather.fluff.max(weather.rainbow);
    let gloom = (1.0 - grey * Vec3::new(0.3, 0.21, 0.12)) * (1.0 - weather.thunder * Vec3::new(0.52, 0.45, 0.28)) * (1.0 - 0.1 * weather.wet);
    // A flash comes from its own side and makes shadows of its own.
    let struck = air.flash > 0.25;
    let slant = if struck { Vec2::new(air.glare, 0.8) } else { slant };
    let flash = Vec3::new(0.8, 0.88, 1.1) * air.flash;
    let now = Sun {
        slant,
        colour: whole * warmth * (1.0 + warm) * share * slant.extend(1.0).length() * if struck { 0.0 } else { 1.0 } + flash * 1.1,
        sky: whole * (1.0 - share * Vec3::new(0.98, 0.9, 0.72)) * gloom * (1.0 + 0.5 * warm) + flash * 0.35,
        lamps: match hour {
            h if h < 7.0 => (7.0 - h).clamp(0.0, 1.0),
            h => ((h - 17.6) / 1.6).clamp(0.0, 1.0),
        }
        .max(0.8 * weather.thunder)
        .max(0.45 * weather.fog),
        lights: weather.lights,
    };
    let inside = Sun { slant: INDOORS, colour: Vec3::new(0.34, 0.3, 0.22) * (0.3 + 0.7 * up), sky: Vec3::new(0.38, 0.36, 0.5).lerp(Vec3::new(0.74, 0.72, 0.68), up), lamps: now.lamps.max(0.3), lights: 0.0 };
    sun.set_if_neq(if map.is_inside(player.at) && moment.0.is_none() { inside } else { now });
}

/// Saves the work while something else fills the screen.
fn rest(mode: Res<State<Mode>>, mut watchers: Query<&mut Camera, With<Watcher>>, mut dusk: Single<&mut Visibility, With<Dusk>>) {
    let hidden = mode.hides_valley();
    watchers.iter_mut().for_each(|mut camera| camera.is_active = !hidden);
    **dusk = if hidden { Visibility::Hidden } else { Visibility::Inherited };
}

/// Keeps both cameras on what the player sees.
fn watch(eye: Single<(&Transform, &Projection), With<Eye>>, mut images: ResMut<Assets<Image>>, mut watchers: Query<(&Watcher, &RenderTarget, &mut Transform, &mut Projection), Without<Eye>>) {
    let (at, Projection::Orthographic(view)) = *eye else { return };
    let seen = view.area.size();
    for (watcher, target, mut transform, mut projection) in &mut watchers {
        let edge = match watcher {
            Watcher::Sight => Vec2::splat(4.0),
            Watcher::Ground => REACH,
        };
        let texels = ((seen + edge * 2.0) * FINE / 2.0).ceil().max(Vec2::ONE) * 2.0;
        let size = Extent3d { width: texels.x as u32, height: texels.y as u32, ..default() };
        let RenderTarget::Image(target) = target else { continue };
        if images.get(&target.handle).is_some_and(|image| image.texture_descriptor.size != size)
            && let Some(mut image) = images.get_mut(&target.handle)
        {
            image.resize(size);
        }
        transform.translation = (at.translation * FINE).round() / FINE;
        let Projection::Orthographic(projection) = &mut *projection else { continue };
        projection.scaling_mode = ScalingMode::Fixed { width: texels.x / FINE, height: texels.y / FINE };
    }
}

fn shine(
    time: Res<Time>,
    sun: Res<Sun>,
    eye: Single<&Transform, With<Eye>>,
    lamps: Query<(&Lamp, &GlobalTransform)>,
    watchers: Query<(&Watcher, &Transform, &Projection), Without<Eye>>,
    dusk: Single<&MeshMaterial2d<Daylight>, With<Dusk>>,
    mut materials: ResMut<Assets<Daylight>>,
    mut glows: Query<(&Glow, &mut Sprite, &mut Transform), (Without<Eye>, Without<Watcher>)>,
) {
    let mut near: Vec<(f32, Vec4)> = if sun.lamps > 0.0 {
        lamps.iter().map(|(lamp, at)| (at.translation().truncate().distance(eye.translation.truncate()) - lamp.radius, at.translation().truncate().extend(lamp.radius).extend(lamp.height))).collect()
    } else {
        Vec::new()
    };
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut shine = Shine {
        sky: sun.sky.extend(1.0),
        sun: sun.colour.extend(sun.lights),
        slant: Vec4::new(sun.slant.x, sun.slant.y, sun.lamps, if sun.lamps.max(sun.lights) > 0.0 { time.elapsed_secs() } else { 0.0 }),
        lamps: std::array::from_fn(|i| near.get(i).map_or(Vec4::ZERO, |(_, lamp)| Vec4::new(lamp.x, -lamp.y, lamp.z * 1.7, lamp.w))),
        ..default()
    };
    for (watcher, at, projection) in &watchers {
        let Projection::Orthographic(OrthographicProjection { scaling_mode: ScalingMode::Fixed { width, height }, .. }) = projection else { continue };
        let area = Vec4::new(at.translation.x - width / 2.0, -at.translation.y - height / 2.0, *width, *height);
        match watcher {
            Watcher::Sight => shine.sight = area,
            Watcher::Ground => shine.ground = area,
        }
    }
    if materials.get(&dusk.0).is_some_and(|m| m.shine != shine)
        && let Some(mut material) = materials.get_mut(&dusk.0)
    {
        material.shine = shine;
    }
    for (glow, mut sprite, mut transform) in &mut glows {
        let Some((_, lamp)) = near.get(glow.0) else {
            if sprite.color != Color::NONE {
                sprite.color = Color::NONE;
            }
            continue;
        };
        let flicker = 0.93 + 0.07 * (time.elapsed_secs() * 2.3 + lamp.x).sin();
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.34 * sun.lamps * flicker);
        sprite.custom_size = Some(Vec2::splat(lamp.z * 1.6));
        transform.translation = Vec3::new(lamp.x, lamp.y + lamp.w, GLOW_LAYER);
    }
}
