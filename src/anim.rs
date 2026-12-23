use bevy::{
    asset::RenderAssetUsages,
    image::ImageLoaderSettings,
    platform::collections::HashMap,
    prelude::*,
    sprite::Anchor,
};
use serde::Deserialize;

/// First frame, last frame, milliseconds per frame.
type Span = (usize, usize, u32);

#[derive(Deserialize)]
struct SheetFile {
    width: u32,
    height: u32,
    frames: u32,
    tags: HashMap<String, Span>,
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
    app.add_systems(PreStartup, load).add_systems(PostUpdate, animate);
}

/// Loads a picture that only the graphics card has to keep.
pub fn picture(assets: &AssetServer, path: impl Into<String>) -> Handle<Image> {
    assets.load_builder().with_settings(|settings: &mut ImageLoaderSettings| settings.asset_usage = RenderAssetUsages::RENDER_WORLD).load(path.into())
}

fn load(mut commands: Commands, assets: Res<AssetServer>, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    let files: HashMap<String, SheetFile> = serde_json::from_str(include_str!("../assets/sheets.json")).expect("generated sheets are valid");
    let sheets = files.into_iter().map(|(name, file)| {
        let size = UVec2::new(file.width, file.height);
        let sheet = Sheet {
            image: picture(&assets, format!("{name}.png")),
            layout: layouts.add(TextureAtlasLayout::from_grid(size, file.frames, 1, None, None)),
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

    /// A single frame, centred on its transform.
    pub fn still(&self, sheet: &str, index: usize) -> Sprite {
        let sheet = &self.0[sheet];
        Sprite::from_atlas_image(sheet.image.clone(), TextureAtlas { layout: sheet.layout.clone(), index })
    }

    /// The first frame of a tag, centred on its transform.
    pub fn tagged(&self, sheet: &str, tag: &str) -> Sprite {
        Sprite::from_atlas_image(self.image(sheet), self.atlas(sheet, tag))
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

/// Only what is in sight moves. The map holds thousands of plants.
fn animate(time: Res<Time>, sheets: Res<Sheets>, mut query: Query<(&mut Animation, &mut Sprite, &ViewVisibility)>) {
    for (mut animation, mut sprite, seen) in &mut query {
        if !seen.get() {
            continue;
        }
        let animation = animation.bypass_change_detection();
        let (from, to, millis) = *animation.span.get_or_insert_with(|| sheets.0[animation.sheet].tags[animation.tag]);
        let index = match animation.held {
            Some(frame) => (from + frame).min(to),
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
