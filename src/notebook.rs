//! Alma's notebook: the way from cherry to cup, her list, the neighbours, and what all the finds are for.

use bevy::prelude::*;
use coffee_sim::{
    beans::{Form, RoastLevel, Variety},
    decor::Kind,
    guests::{Drink, VILLAGERS},
    material::Material,
    story::Wish,
};

use crate::{
    Mode, Play,
    controls::{Control, Controls, YES},
    guests::face_of,
    sound::Sounds,
    ui::{INK, RUST, Ui, roast_icon, spacer, variety_tag},
};

const PAGES: [&str; 5] = ["From cherry to cup", "Alma's list", "Neighbours", "Things you find", "A nicer cafe"];
const HAVE: Color = Color::srgb(0.24, 0.42, 0.22);

#[derive(Resource, Default)]
struct Open(usize);
#[derive(Component)]
struct Paper;

pub fn plugin(app: &mut App) {
    app.init_resource::<Open>().add_systems(OnEnter(Mode::Notebook), open).add_systems(Update, (leaf, write).chain().run_if(in_state(Mode::Notebook)));
}

fn open(mut commands: Commands, ui: Ui, mut sounds: Sounds) {
    sounds.play("page");
    let (_, node) = ui.window(1200.0, 770.0);
    commands.spawn((DespawnOnExit(Mode::Notebook), Paper, ui.frame(true), node));
}

fn leaf(controls: Res<Controls>, mut open: ResMut<Open>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.any_just_pressed([Control::Journal, Control::Back]) || controls.any_just_pressed(YES) {
        sounds.play("page");
        next.set(Mode::World);
        return;
    }
    let step = controls.just_pressed(Control::Right) as usize + (PAGES.len() - 1) * controls.just_pressed(Control::Left) as usize;
    if step > 0 {
        sounds.play("page");
        open.0 = (open.0 + step) % PAGES.len();
    }
}

fn write(mut commands: Commands, ui: Ui, open: Res<Open>, play: Res<Play>, paper: Single<(Entity, Ref<Paper>)>) {
    if !open.is_changed() && !paper.1.is_added() {
        return;
    }
    commands.entity(paper.0).despawn_children().with_children(|paper| {
        paper.spawn(Node { column_gap: px(26), align_items: AlignItems::End, margin: px(12).bottom(), ..default() }).with_children(|tabs| {
            for (i, page) in PAGES.into_iter().enumerate() {
                tabs.spawn(ui.text(page, if i == open.0 { 40.0 } else { 23.0 }, if i == open.0 { INK } else { RUST }));
            }
        });
        match open.0 {
            0 => chain(paper, &ui, &play),
            1 => wishes(paper, &ui, &play),
            2 => neighbours(paper, &ui, &play),
            3 => finds(paper, &ui, &play),
            _ => comfort(paper, &ui, &play),
        }
        paper.spawn(spacer());
        paper.spawn(ui.text("A/D: turn the page    J or Esc: close", 22.0, RUST));
    });
}

/// A picture, a title and a text next to each other, with something at the right end.
fn entry(paper: &mut ChildSpawnerCommands, ui: &Ui, icon: (ImageNode, Node), title: &str, text: &str, right: &str) {
    paper.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), padding: px(3).vertical(), ..default() }).with_children(|row| {
        row.spawn(Node { width: px(76), justify_content: JustifyContent::Center, ..default() }).with_child(icon);
        row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|column| {
            column.spawn(ui.text(title, 29.0, INK));
            column.spawn(ui.text(text, 23.0, RUST));
        });
        row.spawn((ui.text(right, 26.0, HAVE), TextLayout::justify(Justify::Right), Node { max_width: px(230), ..default() }));
    });
}

fn chain(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let have = |form: fn(Form) -> bool| match play.pantry.count(form) {
        0 => String::new(),
        n => format!("you have {n}"),
    };
    let ripe = play.plots.iter().filter(|p| p.is_ripe()).count();
    let drying = play.beds.iter().filter(|b| b.beans.is_some()).count();
    let steps: [(&str, &str, &str, String); 7] = [
        ("seed_valley", "1. Grow", "Plant seeds in the coffee fields and water them daily. Four good days make a bush, and it bears again and again.", if ripe > 0 { format!("{ripe} ripe") } else { String::new() }),
        ("cherry_valley", "2. Pick", "Only the red ones. Green cherries taste of grass, dark ones of vinegar. Cloud coffee grows wild in the forest.", have(|f| f == Form::Cherry)),
        ("washed_valley", "3. Wash", "The river mill rubs the fruit off the beans. Too slow leaves them sticky, too fast breaks them.", have(|f| f == Form::Washed)),
        ("green_valley", "4. Dry", "Spread them on a bed at the sun patio. Turn them every two hours or so, or they spoil on one side.", if drying > 0 { format!("{drying} on the beds") } else { have(|f| f == Form::Green) }),
        ("medium_valley", "5. Roast", "At the brick yard. Valley is best medium, Cloud light, Ember dark. Stop at the crack you want.", have(|f| matches!(f, Form::Roasted(_)))),
        ("espresso", "6. Brew", "Grind 18 grams, tamp it level, stop the shot while it is golden. For a latte, pour a picture into the milk.", String::new()),
        ("coin", "7. Serve", "Turn the sign to open. The ticket shows the drink and the roast they like. The closer, the better the tip.", String::new()),
    ];
    for (icon, title, text, right) in steps {
        entry(paper, ui, ui.icon(icon, 3.0), title, text, &right);
    }
    paper.spawn((ui.text("Every step keeps or loses some quality. The stars tell you how much.", 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn wishes(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    paper.spawn((ui.text("\"Six things this valley needs before the lanterns will fly again.\"", 27.0, INK), Node { margin: px(10).bottom(), ..default() }));
    for wish in Wish::ALL {
        let done = play.granted.contains(&wish);
        let right = if done { "done".into() } else { format!("{} of {}", play.progress(wish), wish.goal()) };
        entry(paper, ui, ui.icon(if done { "check" } else { "wish" }, 3.0), wish.name(), wish.about(), &right);
    }
    let last = if play.festival_seen {
        "\"7. Keep it open.\""
    } else if play.can_light_lanterns() {
        "It is time. Go to the stone circle in the cloud forest when it gets dark."
    } else {
        "Every fulfilled wish lights a stone in the circle up in the cloud forest."
    };
    paper.spawn((ui.text(last, 27.0, INK), Node { margin: px(12).top(), ..default() }));
}

fn neighbours(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    for villager in &VILLAGERS {
        let hearts = play.hearts(villager.id);
        let taste = &villager.taste;
        paper.spawn(Node { align_items: AlignItems::Center, column_gap: px(18), padding: px(4).vertical(), ..default() }).with_children(|row| {
            row.spawn(ui.face(face_of(villager.id), 3.0));
            row.spawn(Node { flex_direction: FlexDirection::Column, width: px(210), ..default() }).with_children(|column| {
                column.spawn(ui.text(villager.name, 30.0, INK));
                column.spawn(ui.text(villager.role, 22.0, RUST));
            });
            row.spawn(Node { width: px(150), ..default() }).with_children(|line| {
                for i in 0..5 {
                    line.spawn(ui.icon(if i < hearts { "heart" } else { "heart_empty" }, 1.7));
                }
            });
            if !play.friendship.contains_key(villager.id) {
                row.spawn(ui.text("You haven't served them yet.", 23.0, RUST));
                return;
            }
            row.spawn(ui.icon(if taste.drink == Drink::Latte { "latte" } else { "espresso" }, 2.5));
            row.spawn(ui.icon(&roast_icon(taste.roast), 2.5));
            let mut words = format!("{} {}", taste.roast.name(), taste.drink.name());
            if let Some(variety) = taste.favourite.filter(|_| hearts >= 1) {
                words += &format!(", loves {}", variety.name());
            }
            if let Some(glaze) = taste.glaze.filter(|_| hearts >= 2) {
                words += &format!(", from a cup in {}", glaze.name());
            }
            words += &format!(". Comes around {}.", villager.hour as u32);
            row.spawn((ui.text(words, 23.0, RUST), Node { flex_grow: 1.0, flex_basis: px(0), ..default() }));
        });
    }
    paper.spawn((ui.text("Friends tell you more about their taste, and at two hearts they bring you something.", 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn finds(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    for material in Material::ALL {
        let place = match material {
            Material::Wood => "At the birch walk, the carpenter's clearing and in the orchard.",
            Material::Stone => "At the old ruins, the duck pond and the river mill.",
            Material::Flower => "In the flower meadow, the orchard and the quiet clearing.",
            Material::Berry => "In the quiet clearing, at the birch walk and the duck pond.",
            Material::Glowcap => "Up in the cloud forest.",
            Material::Clay => "At the potter's bank, down by the water.",
            Material::Kaolin => "High up by the river, at the east end of the cloud forest.",
        };
        let text = format!("{} {place}", material.about());
        entry(paper, ui, ui.icon(material.id(), 3.0), material.name(), &text, &format!("you have {}", play.materials(material)));
    }
    paper.spawn((ui.text("New things lie around every morning.", 24.0, INK), Node { margin: px(8).top(), ..default() }));
}

fn comfort(paper: &mut ChildSpawnerCommands, ui: &Ui, play: &Play) {
    let shelf = format!("{} on the shelf", play.cupboard.len());
    let store = format!("{} in the store room", play.storage.len());
    let charm = format!("{:.0} charm", play.charm());
    let light = roast_icon(RoastLevel::Light).replace(variety_tag(Variety::Valley), variety_tag(Variety::Cloud));
    entry(paper, ui, ui.icon("charm", 3.0), "Charm", "How lovely the cafe is. More guests come, sooner, and they tip better. Different things count more than many of the same. A table with chairs in its own colour counts extra.", &charm);
    entry(paper, ui, ui.icon("hammer", 3.0), "Furniture", "Build it at the bench in the carpenter's clearing. Then press B at the cafe to put it up, move it or change its colour. A chair needs a table within reach.", &store);
    entry(paper, ui, ui.icon("vase", 3.0), "Cups", "Shape clay on the potter's wheel, then light the kiln with two pieces of wood. After four hours the cups are done.", &shelf);
    entry(paper, ui, ui.picture("wares", 0, 3.0), "Tulip cup", "For espresso. A bowl is for lattes, and a mug is fine for both.", "");
    entry(paper, ui, ui.picture("wares", 5, 3.0), "Glaze", "Berries make rose, glowcaps make sky, flowers make sun. White clay turns into porcelain.", "");
    entry(paper, ui, ui.icon(&light, 3.0), "Notice board", "By the terrace. Small favours for the neighbours. They pay well and make friends.", &format!("{} notes", play.board.len()));
    let pieces = Kind::ALL.into_iter().filter(|k| play.decor.iter().any(|p| p.kind == *k)).count();
    paper.spawn((ui.text(format!("You have put up {pieces} of {} kinds of furniture.", Kind::ALL.len()), 24.0, INK), Node { margin: px(8).top(), ..default() }));
}
