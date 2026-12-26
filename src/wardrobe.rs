//! Paints the sheets of the player, by hand and with every tool, whenever the look changes.

use bevy::{
    asset::RenderAssetUsages,
    image::ImageLoaderSettings,
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use coffee_sim::{
    look::{self, Look},
    pixels::Tone,
};
use serde::Deserialize;

use crate::{
    Mode, Play,
    anim::Sheets,
    together::{Party, SEATS},
};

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

/// The pictures of one player, for every kind of sheet.
struct Closet {
    /// Empty for the player of this computer, whose pictures are the sheets themselves.
    pictures: HashMap<String, Handle<Image>>,
    reliefs: [Handle<Image>; 3],
    worn: [Option<Look>; 3],
}

impl Closet {
    fn new(images: &Assets<Image>, pictures: HashMap<String, Handle<Image>>) -> Self {
        Self { pictures, reliefs: [(); 3].map(|()| images.reserve_handle()), worn: [const { None }; 3] }
    }

    fn relief(&self, sheet: &str) -> Option<Handle<Image>> {
        Kind::ALL.into_iter().find(|kind| kind.sheets().iter().any(|name| name == sheet)).map(|kind| self.reliefs[kind as usize].clone())
    }
}

/// Whose clothes these are: a friend at this seat, or the player of this computer.
type Whose = Option<u8>;

#[derive(Resource)]
pub struct Wardrobe {
    colours: Colours,
    own: Closet,
    friends: Vec<Closet>,
    work: Option<(Whose, Kind, Look, Work)>,
}

impl Wardrobe {
    pub fn relief(&self, sheet: &str) -> Option<Handle<Image>> {
        self.own.relief(sheet)
    }

    /// The picture of a friend.
    pub fn picture(&self, seat: u8, sheet: &str) -> Option<Handle<Image>> {
        self.friends.get(seat as usize)?.pictures.get(sheet).cloned()
    }

    /// Every sheet of every friend: its name, its picture and its relief.
    pub fn of_friends(&self) -> impl Iterator<Item = (&str, &Handle<Image>, Handle<Image>)> {
        self.friends.iter().flat_map(|closet| closet.pictures.iter().filter_map(|(name, picture)| Some((name.as_str(), picture, closet.relief(name)?))))
    }

    fn closet(&mut self, whose: Whose) -> &mut Closet {
        match whose {
            Some(seat) => &mut self.friends[seat as usize],
            None => &mut self.own,
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, |mut commands: Commands, images: Res<Assets<Image>>| {
        let colours = serde_json::from_str(include_str!("../assets/wardrobe.json")).expect("the generated colours are valid");
        let pictures = || Kind::ALL.into_iter().flat_map(Kind::sheets).map(|name| (name, images.reserve_handle())).collect();
        let friends = (0..SEATS).map(|_| Closet::new(&images, pictures())).collect();
        commands.insert_resource(Wardrobe { colours, own: Closet::new(&images, HashMap::default()), friends, work: None });
    })
    .add_systems(Update, fit);
}

fn fit(mode: Res<State<Mode>>, play: Res<Play>, party: Res<Party>, assets: Res<AssetServer>, sheets: Res<Sheets>, mut wardrobe: ResMut<Wardrobe>, mut images: ResMut<Assets<Image>>) {
    let wardrobe = wardrobe.bypass_change_detection();
    match wardrobe.work.take() {
        None => {
            // While somebody tries things on, the tools can wait.
            let kinds = if **mode == Mode::Mirror { &Kind::ALL[..1] } else { &Kind::ALL };
            let everybody = std::iter::once((None, &play.look)).chain(party.mates.iter().map(|(seat, mate)| (Some(*seat), &mate.look)));
            let wanted = kinds.iter().flat_map(|&kind| everybody.clone().map(move |(whose, look)| (whose, kind, look)));
            let Some((whose, kind, look)) = wanted.into_iter().find(|(whose, kind, look)| wardrobe.closet(*whose).worn[*kind as usize].as_ref() != Some(*look)) else { return };
            let layer = |name: String| {
                let settings = |settings: &mut ImageLoaderSettings| settings.asset_usage = RenderAssetUsages::MAIN_WORLD;
                assets.load_builder().with_settings(settings).load(format!("wardrobe/{}_{name}.png", kind.name()))
            };
            wardrobe.work = Some((whose, kind, look.clone(), Work::Fetching(look.layers().into_iter().map(layer).collect())));
        }
        Some((None, _, look, _)) if look != play.look => (),
        Some((whose, kind, look, Work::Fetching(handles))) => {
            let layers: Option<Vec<&Image>> = handles.iter().map(|handle| images.get(handle)).collect();
            let work = match layers {
                Some(layers) => Work::Painting(paint(&wardrobe.colours, kind, &look, sheets.size(&kind.sheets()[0]), &layers)),
                None => Work::Fetching(handles),
            };
            wardrobe.work = Some((whose, kind, look, work));
        }
        Some((whose, kind, look, Work::Painting(mut task))) => {
            let Some(painted) = block_on(poll_once(&mut task)) else {
                wardrobe.work = Some((whose, kind, look, Work::Painting(task)));
                return;
            };
            let picture = |data, format| {
                let size = Extent3d { width: painted.size.x, height: painted.size.y, depth_or_array_layers: 1 };
                Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD)
            };
            let closet = wardrobe.closet(whose);
            for (name, data) in kind.sheets().iter().zip(painted.sheets) {
                let place = closet.pictures.get(name).map_or_else(|| sheets.image(name).id(), Handle::id);
                images.insert(place, picture(data, TextureFormat::Rgba8UnormSrgb)).expect("the place was kept free");
            }
            images.insert(closet.reliefs[kind as usize].id(), picture(painted.relief, TextureFormat::Rgba8Unorm)).expect("the place was kept free");
            closet.worn[kind as usize] = Some(look);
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
