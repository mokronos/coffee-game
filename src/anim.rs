use bevy::{platform::collections::HashMap, prelude::*, sprite::Anchor};
use serde::Deserialize;

#[derive(Deserialize)]
struct SheetFile {
    frames: Vec<FrameEntry>,
    meta: Meta,
}

#[derive(Deserialize)]
struct FrameEntry {
    frame: FrameRect,
    duration: u32,
}

#[derive(Deserialize)]
struct FrameRect {
    w: u32,
    h: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Meta {
    frame_tags: Vec<Tag>,
}

#[derive(Deserialize)]
struct Tag {
    name: String,
    from: usize,
    to: usize,
}

struct Sheet {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    seconds: Vec<f32>,
    tags: HashMap<String, (usize, usize)>,
}

#[derive(Resource)]
pub struct Sheets(HashMap<&'static str, Sheet>);

macro_rules! sheet_files {
    ($($name:literal),* $(,)?) => {
        [$(($name, include_str!(concat!("../assets/", $name, ".json")))),*]
    };
}

#[derive(Component)]
pub struct Animation {
    sheet: &'static str,
    tag: &'static str,
    elapsed: f32,
}

impl Animation {
    pub fn play(&mut self, tag: &'static str) {
        if self.tag != tag {
            self.tag = tag;
            self.elapsed = 0.0;
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, load).add_systems(PostUpdate, animate);
}

fn load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let files = sheet_files![
        "barista", "espresso_machine", "coffee_plant", "roaster", "cafe_corner", "stars", "pitcher",
        "cup_top", "table_top", "room",
    ];
    let sheets = files.into_iter().map(|(name, json)| {
        let file: SheetFile = serde_json::from_str(json).expect("generated sheet is valid");
        let size = UVec2::new(file.frames[0].frame.w, file.frames[0].frame.h);
        let layout = TextureAtlasLayout::from_grid(size, file.frames.len() as u32, 1, None, None);
        let sheet = Sheet {
            image: assets.load(format!("{name}.png")),
            layout: layouts.add(layout),
            seconds: file.frames.iter().map(|f| f.duration as f32 / 1000.0).collect(),
            tags: file.meta.frame_tags.into_iter().map(|t| (t.name, (t.from, t.to))).collect(),
        };
        (name, sheet)
    });
    commands.insert_resource(Sheets(sheets.collect()));
}

impl Sheets {
    /// A single frame, centred on its transform.
    pub fn still(&self, name: &str, index: usize) -> Sprite {
        let sheet = &self.0[name];
        Sprite::from_atlas_image(sheet.image.clone(), TextureAtlas { layout: sheet.layout.clone(), index })
    }

    /// A looping animation standing on its transform.
    pub fn looping(&self, sheet: &'static str, tag: &'static str) -> impl Bundle {
        let first = self.0[sheet].tags[tag].0;
        (self.still(sheet, first), Anchor::BOTTOM_CENTER, Animation { sheet, tag, elapsed: 0.0 })
    }
}

fn animate(time: Res<Time>, sheets: Res<Sheets>, mut query: Query<(&mut Animation, &mut Sprite)>) {
    for (mut animation, mut sprite) in &mut query {
        let sheet = &sheets.0[animation.sheet];
        let (from, to) = sheet.tags[animation.tag];
        let seconds = sheet.seconds[from];
        animation.elapsed = (animation.elapsed + time.delta_secs()) % (seconds * (to - from + 1) as f32);
        let index = (from + (animation.elapsed / seconds) as usize).min(to);
        if let Some(atlas) = &mut sprite.texture_atlas
            && atlas.index != index
        {
            atlas.index = index;
        }
    }
}
