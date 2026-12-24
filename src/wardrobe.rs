//! Paints the sheets of the player, by hand and with every tool, whenever the look changes.

use bevy::{
    asset::RenderAssetUsages,
    image::ImageLoaderSettings,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use coffee_sim::{
    look::{self, Look},
    pixels::Tone,
};
use serde::Deserialize;

use crate::{Mode, Play, anim::Sheets};

const METALS: [&str; 4] = ["old", "copper", "iron", "star"];
/// The metal whose sheet the light looks at. Their shapes are the same.
const TYPICAL: usize = 2;

/// Walking and living, then working with the axe and with the pickaxe.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Player,
    Axe,
    Pick,
}

impl Kind {
    const ALL: [Self; 3] = [Self::Player, Self::Axe, Self::Pick];

    fn name(self) -> &'static str {
        ["player", "axe", "pick"][self as usize]
    }

    /// The sheets it is painted on, one for each metal.
    fn sheets(self) -> Vec<String> {
        match self {
            Self::Player => vec!["player".into()],
            _ => METALS.iter().map(|metal| format!("{}_{metal}_work", self.name())).collect(),
        }
    }
}

#[derive(Deserialize)]
struct Colours {
    /// Whatever has the same colour for everybody.
    fixed: Vec<Tone>,
    metals: Vec<Vec<Tone>>,
}

struct Painted {
    size: UVec2,
    sheets: Vec<Vec<u8>>,
    relief: Vec<u8>,
}

enum Work {
    Fetching(Vec<Handle<Image>>),
    Painting(Task<Painted>),
}

#[derive(Resource)]
pub struct Wardrobe {
    colours: Colours,
    reliefs: [Handle<Image>; 3],
    worn: [Option<Look>; 3],
    work: Option<(Kind, Look, Work)>,
}

impl Wardrobe {
    pub fn relief(&self, sheet: &str) -> Option<Handle<Image>> {
        Kind::ALL.into_iter().find(|kind| kind.sheets().iter().any(|name| name == sheet)).map(|kind| self.reliefs[kind as usize].clone())
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, |mut commands: Commands, images: Res<Assets<Image>>| {
        let colours = serde_json::from_str(include_str!("../assets/wardrobe.json")).expect("the generated colours are valid");
        commands.insert_resource(Wardrobe { colours, reliefs: [(); 3].map(|()| images.reserve_handle()), worn: [const { None }; 3], work: None });
    })
    .add_systems(Update, fit);
}

fn fit(mode: Res<State<Mode>>, play: Res<Play>, assets: Res<AssetServer>, sheets: Res<Sheets>, mut wardrobe: ResMut<Wardrobe>, mut images: ResMut<Assets<Image>>) {
    let wardrobe = wardrobe.bypass_change_detection();
    match wardrobe.work.take() {
        None => {
            // While somebody tries things on, the tools can wait.
            let kinds = if **mode == Mode::Mirror { &Kind::ALL[..1] } else { &Kind::ALL };
            let Some(&kind) = kinds.iter().find(|&&kind| wardrobe.worn[kind as usize].as_ref() != Some(&play.look)) else { return };
            let layer = |name: String| {
                let settings = |settings: &mut ImageLoaderSettings| settings.asset_usage = RenderAssetUsages::MAIN_WORLD;
                assets.load_builder().with_settings(settings).load(format!("wardrobe/{}_{name}.png", kind.name()))
            };
            wardrobe.work = Some((kind, play.look.clone(), Work::Fetching(play.look.layers().into_iter().map(layer).collect())));
        }
        Some((_, look, _)) if look != play.look => (),
        Some((kind, look, Work::Fetching(handles))) => {
            let layers: Option<Vec<&Image>> = handles.iter().map(|handle| images.get(handle)).collect();
            let work = match layers {
                Some(layers) => Work::Painting(paint(&wardrobe.colours, kind, &look, sheets.size(&kind.sheets()[0]), &layers)),
                None => Work::Fetching(handles),
            };
            wardrobe.work = Some((kind, look, work));
        }
        Some((kind, look, Work::Painting(mut task))) => {
            let Some(painted) = block_on(poll_once(&mut task)) else {
                wardrobe.work = Some((kind, look, Work::Painting(task)));
                return;
            };
            let picture = |data, format| {
                let size = Extent3d { width: painted.size.x, height: painted.size.y, depth_or_array_layers: 1 };
                Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD)
            };
            for (name, data) in kind.sheets().iter().zip(painted.sheets) {
                images.insert(sheets.image(name).id(), picture(data, TextureFormat::Rgba8UnormSrgb)).expect("the place was kept free");
            }
            images.insert(wardrobe.reliefs[kind as usize].id(), picture(painted.relief, TextureFormat::Rgba8Unorm)).expect("the place was kept free");
            wardrobe.worn[kind as usize] = Some(look);
        }
    }
}

fn paint(colours: &Colours, kind: Kind, look: &Look, frame: Vec2, layers: &[&Image]) -> Task<Painted> {
    let size = layers[0].size();
    let layers: Vec<Vec<u8>> = layers.iter().map(|layer| layer.data.clone().expect("layers stay in memory")).collect();
    let own = look.colours();
    let metals = if kind == Kind::Player { &colours.metals[..1] } else { &colours.metals[..] };
    let palettes: Vec<Vec<Tone>> = metals.iter().map(|metal| own.iter().chain(metal).chain(&colours.fixed).copied().collect()).collect();
    AsyncComputeTaskPool::get().spawn(async move {
        let layers: Vec<&[u8]> = layers.iter().map(Vec::as_slice).collect();
        let sheets: Vec<Vec<u8>> = palettes.iter().map(|palette| look::dress(&layers, palette)).collect();
        let relief = look::relief(&sheets[TYPICAL.min(sheets.len() - 1)], size.x as usize, frame.x as usize);
        Painted { size, sheets, relief }
    })
}
