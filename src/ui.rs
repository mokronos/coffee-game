//! Shared look of everything that is not part of the valley.

use bevy::{ecs::system::SystemParam, prelude::*, ui::VisualBox};
use coffee_sim::beans::{Beans, Form, RoastLevel, Variety};

use crate::{anim::Sheets, list::ListRow};

pub const CREAM: Color = Color::srgb(1.0, 0.98, 0.918);
pub const SOFT: Color = Color::srgb(0.89, 0.725, 0.55);
pub const GOLD: Color = Color::srgb(1.0, 0.898, 0.541);
pub const INK: Color = Color::srgb(0.169, 0.102, 0.141);
pub const RUST: Color = Color::srgb(0.588, 0.341, 0.227);
pub const SHADE: Color = Color::srgba(0.169, 0.102, 0.141, 0.62);
/// Behind the chosen row of a menu, on wood as well as on paper.
pub const PICKED: Color = Color::srgba(0.169, 0.102, 0.141, 0.3);

#[derive(Resource)]
pub struct PixelFont(pub Handle<Font>);

pub fn plugin(app: &mut App) {
    app.add_systems(PreStartup, |mut commands: Commands, assets: Res<AssetServer>| {
        commands.insert_resource(PixelFont(assets.load("fonts/Jersey10.ttf")));
    })
    .add_systems(Update, |window: Single<&Window, Changed<Window>>, mut scale: ResMut<UiScale>| {
        scale.0 = (window.width() / 1440.0).min(window.height() / 810.0);
    });
}

#[derive(SystemParam)]
pub struct Ui<'w> {
    pub sheets: Res<'w, Sheets>,
    font: Res<'w, PixelFont>,
}

impl Ui<'_> {
    pub fn text(&self, text: impl Into<String>, size: f32, color: Color) -> (Text, TextFont, TextColor) {
        (Text::new(text), TextFont { font: self.font.0.clone().into(), font_size: size.into(), ..default() }, TextColor(color))
    }

    /// Wooden frame around a dark face, or a paper one.
    pub fn frame(&self, paper: bool) -> ImageNode {
        let slicer = TextureSlicer { border: BorderRect::from(6.0), max_corner_scale: 3.0, ..default() };
        let mut atlas = self.sheets.atlas("panel", "frames");
        atlas.index = paper as usize;
        ImageNode::from_atlas_image(self.sheets.image("panel"), atlas).with_mode(NodeImageMode::Sliced(slicer)).with_visual_box(VisualBox::BorderBox)
    }

    /// One frame of any sheet, enlarged.
    pub fn picture(&self, sheet: &str, frame: usize, scale: f32) -> (ImageNode, Node) {
        let size = self.sheets.size(sheet) * scale;
        let mut atlas = self.sheets.atlas_of(sheet);
        atlas.index = frame;
        (ImageNode::from_atlas_image(self.sheets.image(sheet), atlas), Node { width: px(size.x), height: px(size.y), flex_shrink: 0.0, ..default() })
    }

    /// The first frame of a tag, enlarged.
    pub fn tagged(&self, sheet: &str, tag: &str, scale: f32) -> (ImageNode, Node) {
        self.picture(sheet, self.sheets.atlas(sheet, tag).index, scale)
    }

    pub fn icon(&self, tag: &str, scale: f32) -> (ImageNode, Node) {
        self.tagged("icons", tag, scale)
    }

    pub fn face(&self, index: usize, scale: f32) -> (ImageNode, Node) {
        self.picture("portraits", index, scale)
    }

    /// A row of the menu on screen.
    pub fn row<'a>(&self, parent: &'a mut ChildSpawnerCommands, index: usize) -> EntityCommands<'a> {
        let node = Node { align_items: AlignItems::Center, column_gap: px(14), padding: UiRect::axes(px(12), px(5)), ..default() };
        parent.spawn((ListRow(index), node, BackgroundColor(Color::NONE)))
    }

    /// A panel in the middle of the screen, with a title and room for a menu. It grows with what it holds.
    pub fn window(&self, width: f32, min_height: f32) -> (ImageNode, Node) {
        let node = Node {
            position_type: PositionType::Absolute,
            align_self: AlignSelf::Center,
            left: percent(50),
            margin: px(-width / 2.0).left(),
            width: px(width),
            min_height: px(min_height),
            padding: UiRect::axes(px(44), px(36)),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            ..default()
        };
        (self.frame(false), node)
    }
}

pub fn spacer() -> Node {
    Node { flex_grow: 1.0, ..default() }
}

/// Stars that follow the quality while a mini game is running.
#[derive(Component)]
struct LiveStar(usize);

#[derive(SystemParam)]
pub struct LiveStars<'w, 's> {
    sheets: Res<'w, Sheets>,
    stars: Query<'w, 's, (&'static LiveStar, &'static mut ImageNode)>,
}

impl LiveStars<'_, '_> {
    pub fn show(&mut self, quality: f32) {
        let [empty, full] = ["star0", "star3"].map(|tag| self.sheets.atlas("icons", tag).index);
        for (star, mut image) in &mut self.stars {
            let wanted = if star.0 < star_count(quality) { full } else { empty };
            if image.texture_atlas.as_ref().is_some_and(|atlas| atlas.index != wanted)
                && let Some(atlas) = &mut image.texture_atlas
            {
                atlas.index = wanted;
            }
        }
    }
}

pub fn live_stars(parent: &mut ChildSpawnerCommands, ui: &Ui) {
    parent.spawn(Node::default()).with_children(|row| {
        for i in 0..5 {
            row.spawn((LiveStar(i), ui.icon("star3", 2.0)));
        }
    });
}

/// Quality from 0 to 1 as one of five stars.
pub fn star_count(quality: f32) -> usize {
    ((quality * 5.0).round() as usize).clamp(1, 5)
}

pub fn stars(parent: &mut ChildSpawnerCommands, ui: &Ui, quality: f32, scale: f32) {
    parent.spawn(Node::default()).with_children(|row| {
        for i in 0..5 {
            row.spawn(ui.icon(if i < star_count(quality) { "star3" } else { "star0" }, scale));
        }
    });
}

pub fn variety_tag(variety: Variety) -> &'static str {
    match variety {
        Variety::Valley => "valley",
        Variety::Cloud => "cloud",
        Variety::Ember => "ember",
    }
}

pub fn seed_icon(variety: Variety) -> String {
    format!("seed_{}", variety_tag(variety))
}

pub fn roast_icon(level: RoastLevel) -> String {
    format!("{}_valley", level.name())
}

pub fn bean_icon(beans: &Beans) -> String {
    let form = match beans.form {
        Form::Cherry => "cherry",
        Form::Unripe => "unripe",
        Form::Washed => "washed",
        Form::Green => "green",
        Form::Roasted(level) => level.name(),
    };
    format!("{form}_{}", variety_tag(beans.variety))
}

/// A bar with coloured zones and a marker, for judging a value at a glance.
#[derive(Component)]
pub struct GaugeMarker(pub usize);
#[derive(Component)]
pub struct GaugeZone;
#[derive(Component)]
pub struct GaugeFill(pub usize);
#[derive(Component)]
pub struct Caption;

pub struct Zone {
    pub from: f32,
    pub to: f32,
    pub color: Color,
    pub label: &'static str,
}

pub fn gauge(parent: &mut ChildSpawnerCommands, ui: &Ui, id: usize, title: &str, zones: &[Zone]) {
    let bar = Node { width: px(620), height: px(34), border: px(3).all(), margin: px(6).top(), ..default() };
    parent.spawn(ui.text(title, 24.0, SOFT));
    parent.spawn((bar, BorderColor::all(INK), BackgroundColor(Color::srgb_u8(0x3f, 0x22, 0x29)))).with_children(|bar| {
        let full = |from: f32, to: f32| Node {
            position_type: PositionType::Absolute,
            left: percent(from * 100.0),
            width: percent((to - from) * 100.0),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        };
        bar.spawn((GaugeFill(id), full(0.0, 0.0), BackgroundColor(Color::srgba_u8(0xff, 0xe5, 0x8a, 0x40))));
        for zone in zones {
            bar.spawn((GaugeZone, full(zone.from, zone.to), BackgroundColor(zone.color))).with_child(ui.text(zone.label, 22.0, INK));
        }
        let marker = Node { position_type: PositionType::Absolute, width: px(8), height: px(46), top: px(-9), border: px(2).all(), ..default() };
        bar.spawn((GaugeMarker(id), marker, BackgroundColor(CREAM), BorderColor::all(INK)));
    });
}

/// Panel along the lower edge, where the mini games explain themselves.
pub fn lower_panel(ui: &Ui) -> impl Bundle + use<> {
    (
        ui.frame(false),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(24),
            left: px(360),
            width: px(720),
            padding: UiRect::axes(px(46), px(30)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        },
    )
}

pub fn set_text(text: &mut Mut<Text>, wanted: impl AsRef<str>) {
    if text.0 != wanted.as_ref() {
        text.0 = wanted.as_ref().into();
    }
}
