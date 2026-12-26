use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::add_visibility_class,
    image::ImageLoaderSettings,
    platform::collections::HashMap,
    prelude::*,
    sprite::Anchor,
};
use serde::Deserialize;

use crate::{player::Player, weather::Air};

/// Plants up to this height give way to legs.
const LOW: f32 = 34.0;

/// First frame, last frame, milliseconds per frame. With zero milliseconds the frames go from bent left to bent right.
type Span = (usize, usize, u32);

#[derive(Deserialize)]
struct SheetFile {
    /// In pixels of the map.
    width: u32,
    height: u32,
    /// Texels for every pixel of the map.
    density: u32,
    frames: u32,
    tags: HashMap<String, Span>,
    /// Which layers of the wardrobe it is painted from.
    worn: Option<String>,
}

struct Sheet {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    size: Vec2,
    tags: HashMap<String, Span>,
}

#[derive(Resource)]
pub struct Sheets(HashMap<String, Sheet>);

#[derive(Component)]
pub struct Animation {
    sheet: &'static str,
    tag: &'static str,
    elapsed: f32,
    pub speed: f32,
    held: Option<usize>,
    /// The frames of the tag, once they have been looked up.
    span: Option<Span>,
}

impl Animation {
    pub fn tag(&self) -> &'static str {
        self.tag
    }

    pub fn sheet(&self) -> &'static str {
        self.sheet
    }

    /// Goes on with the pictures of another sheet.
    pub fn change(&mut self, sheets: &Sheets, sheet: &'static str, sprite: &mut Sprite) {
        if self.sheet != sheet {
            (self.sheet, self.span) = (sheet, None);
            *sprite = Sprite { color: sprite.color, ..sheets.still(sheet, 0) };
        }
    }

    pub fn play(&mut self, tag: &'static str) {
        self.held = None;
        if self.tag != tag {
            self.tag = tag;
            self.span = None;
            self.elapsed = 0.0;
        }
    }

    /// Shows one frame of a tag without moving.
    pub fn hold(&mut self, tag: &'static str, frame: usize) {
        if self.tag != tag {
            self.tag = tag;
            self.span = None;
        }
        self.held = Some(frame);
    }
}

pub fn plugin(app: &mut App) {
    // Bevy 0.20.1 only lays out text for cameras that see sprites, but does not count plain sprites.
    app.world_mut().register_component_hooks::<Sprite>().on_add(add_visibility_class::<Sprite>);
    app.add_systems(PreStartup, load).add_systems(PostUpdate, animate);
}

/// Loads a picture that only the graphics card has to keep.
pub fn picture(assets: &AssetServer, path: impl Into<String>) -> Handle<Image> {
    assets.load_builder().with_settings(|settings: &mut ImageLoaderSettings| settings.asset_usage = RenderAssetUsages::RENDER_WORLD).load(path.into())
}

fn load(mut commands: Commands, assets: Res<AssetServer>, images: Res<Assets<Image>>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    let files: HashMap<String, SheetFile> = serde_json::from_str(include_str!("../assets/sheets.json")).expect("generated sheets are valid");
    let sheets = files.into_iter().map(|(name, file)| {
        let size = UVec2::new(file.width, file.height);
        let sheet = Sheet {
            image: if file.worn.is_some() { images.reserve_handle() } else { picture(&assets, format!("{name}.png")) },
            layout: layouts.add(TextureAtlasLayout::from_grid(size * file.density, file.frames, 1, None, None)),
            size: size.as_vec2(),
            tags: file.tags,
        };
        (name, sheet)
    });
    commands.insert_resource(Sheets(sheets.collect()));
}

impl Sheets {
    pub fn size(&self, sheet: &str) -> Vec2 {
        self.0[sheet].size
    }

    pub fn image(&self, sheet: &str) -> Handle<Image> {
        self.0[sheet].image.clone()
    }

    pub fn has(&self, sheet: &str, tag: &str) -> bool {
        self.0[sheet].tags.contains_key(tag)
    }

    pub fn atlas_of(&self, sheet: &str) -> TextureAtlas {
        TextureAtlas { layout: self.0[sheet].layout.clone(), index: 0 }
    }

    pub fn atlas(&self, sheet: &str, tag: &str) -> TextureAtlas {
        TextureAtlas { layout: self.0[sheet].layout.clone(), index: self.0[sheet].tags[tag].0 }
    }

    /// The frame of a tag that shows after some time.
    pub fn frame(&self, sheet: &str, tag: &str, seconds: f32) -> usize {
        let (from, to, millis) = self.0[sheet].tags[tag];
        from + (seconds * 1000.0 / millis as f32) as usize % (to - from + 1)
    }

    /// A single frame, centred on its transform.
    pub fn still(&self, sheet: &str, index: usize) -> Sprite {
        let sheet = &self.0[sheet];
        Sprite { custom_size: Some(sheet.size), ..Sprite::from_atlas_image(sheet.image.clone(), TextureAtlas { layout: sheet.layout.clone(), index }) }
    }

    /// The first frame of a tag, centred on its transform.
    pub fn tagged(&self, sheet: &str, tag: &str) -> Sprite {
        self.still(sheet, self.0[sheet].tags[tag].0)
    }

    /// A looping animation standing on its transform.
    pub fn looping(&self, sheet: &'static str, tag: &'static str) -> impl Bundle + use<> {
        (self.tagged(sheet, tag), Anchor::BOTTOM_CENTER, Animation { sheet, tag, elapsed: 0.0, speed: 1.0, held: None, span: None })
    }

    /// Like `looping`, but starting somewhere in the middle so that a forest does not sway in step.
    pub fn looping_from(&self, sheet: &'static str, tag: &'static str, offset: f32) -> impl Bundle + use<> {
        (self.tagged(sheet, tag), Anchor::BOTTOM_CENTER, Animation { sheet, tag, elapsed: offset, speed: 1.0, held: None, span: None })
    }
}

/// How hard it blows somewhere, from 0 to 1. Gusts wander across the valley from the west.
fn gust(at: Vec2, seconds: f32, wind: f32) -> f32 {
    let along = at.x * 0.007 - at.y * 0.0025;
    let near = 0.5 + 0.5 * (along - seconds * 0.5).sin();
    let far = 0.5 + 0.5 * (along * 0.37 - seconds * 0.21 + 1.3).sin();
    near * far * (0.75 + 0.9 * wind) + 0.45 * wind
}

/// How far a plant bends, from 0 for left to 1 for right. Tall ones answer slowly.
fn bend(at: Vec2, height: f32, phase: f32, seconds: f32, wind: f32) -> f32 {
    let gust = gust(at, seconds, wind);
    let own = seconds * 13.0 / height.sqrt() * (0.85 + 0.3 * (phase * 7.0).fract()) + phase * 5.0;
    0.42 + 0.32 * gust + (0.06 + 0.17 * gust) * (own.sin() + 0.35 * (own * 2.3).sin())
}

/// How far to the side somebody pushes low plants on the way through, from -1 for left to 1 for right.
fn brush(at: Vec2, height: f32, walker: Vec2) -> f32 {
    let gap = at - walker;
    if height > LOW || gap.x.abs() > 13.0 || !(-9.0..7.0).contains(&gap.y) {
        return 0.0;
    }
    (1.0 - gap.x.abs() / 13.0) * if gap.x < 0.0 { -1.0 } else { 1.0 }
}

/// Only what is in sight moves. The map holds thousands of plants.
pub fn animate(player: Single<&Player>, air: Res<Air>, time: Res<Time>, clock: Res<Time<Real>>, sheets: Res<Sheets>, mut query: Query<(&mut Animation, &mut Sprite, &GlobalTransform, &ViewVisibility)>) {
    for (mut animation, mut sprite, transform, seen) in &mut query {
        if !seen.get() {
            continue;
        }
        let animation = animation.bypass_change_detection();
        let sheet = animation.sheet;
        let (from, to, millis) = *animation.span.get_or_insert_with(|| sheets.0[sheet].tags[animation.tag]);
        let index = match animation.held {
            Some(frame) => (from + frame).min(to),
            None if millis == 0 => {
                let (at, height) = (transform.translation().truncate(), sheets.0[sheet].size.y);
                let bend = bend(at, height, animation.elapsed, clock.elapsed_secs(), air.sky.wind) + 0.7 * brush(at, height, player.at * Vec2::new(1.0, -1.0));
                from + (bend.clamp(0.0, 1.0) * (to - from) as f32).round() as usize
            }
            None => {
                let seconds = millis as f32 / 1000.0;
                let step = time.delta_secs() * animation.speed;
                animation.elapsed = (animation.elapsed + step) % (seconds * (to - from + 1) as f32);
                (from + (animation.elapsed / seconds) as usize).min(to)
            }
        };
        if sprite.texture_atlas.as_ref().is_some_and(|atlas| atlas.index != index)
            && let Some(atlas) = &mut sprite.texture_atlas
        {
            atlas.index = index;
        }
    }
}
