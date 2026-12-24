//! Choosing what the player looks like: before a new game, and later in the magic mirror at home.

use bevy::{prelude::*, ui::UiGlobalTransform};
use coffee_text::tr;
use coffee_sim::{
    look::{Look, Part},
    rng::Rng,
    skills::Perk,
};

use crate::{
    Mode, Play,
    anim::Sheets,
    controls::{Control, Controls},
    list::{List, is_under},
    sound::Sounds,
    ui::{CREAM, GOLD, INK, SOFT, Ui, spacer},
};

const SURPRISE: usize = Part::ALL.len();
const DONE: usize = SURPRISE + 1;
/// What the reflection does, and for how many seconds.
const SHOW: [(&str, f32); 7] = [("idle", 2.2), ("walk_down", 1.5), ("walk_right", 1.5), ("walk_up", 1.5), ("walk_left", 1.5), ("cheer", 1.2), ("stretch", 1.55)];
const GLASS: f32 = 3.0;
const REFLECTION: f32 = 9.0;

#[derive(Resource)]
struct Fitting {
    /// The last look that could be kept.
    before: Look,
    age: f32,
    rng: Rng,
}

#[derive(Component)]
struct Rows;
#[derive(Component)]
struct Reflection;
#[derive(Component)]
struct Swatch(usize);

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Mode::Mirror), open)
        .add_systems(Update, (choose, draw, pose).chain().run_if(in_state(Mode::Mirror)))
        .add_systems(OnExit(Mode::Mirror), |mut commands: Commands| commands.remove_resource::<Fitting>());
}

fn open(mut commands: Commands, ui: Ui, time: Res<Time<Real>>, play: Res<Play>, mut list: ResMut<List>) {
    *list = List::new(DONE + 1);
    commands.insert_resource(Fitting { before: play.look.clone(), age: 0.0, rng: Rng::new((time.elapsed().as_nanos() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)) });
    let whole = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), align_items: AlignItems::Center, justify_content: JustifyContent::Center, column_gap: px(70), ..default() };
    commands.spawn((DespawnOnExit(Mode::Mirror), whole, BackgroundColor(Color::srgb_u8(0x2d, 0x24, 0x3c)))).with_children(|screen| {
        let (glass, node) = ui.picture("mirror_frame", 0, GLASS);
        screen.spawn((glass, Node { align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_shrink: 0.0, ..node })).with_children(|frame| {
            let (image, node) = ui.tagged("player", "idle", REFLECTION);
            frame.spawn((Reflection, image, Node { margin: px(30).top(), ..node }));
        });
        let (frame, node) = ui.window(660.0, 0.0);
        screen.spawn((Rows, frame, Node { position_type: PositionType::Relative, left: auto(), margin: default(), ..node }));
    });
}

fn choose(
    controls: Res<Controls>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    swatches: Query<(&Swatch, &ComputedNode, &UiGlobalTransform)>,
    list: Res<List>,
    mut fitting: ResMut<Fitting>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut sounds: Sounds,
) {
    let taken = list.chosen().is_some();
    let back = controls.just_pressed(Control::Back);
    // Nobody knows about the secret ones before the first day.
    let all_hairs = play.intro_seen;
    if back || taken && list.row == DONE {
        if play.look.is_secret() && !play.knows_how(Perk::ManyFaces) {
            play.look = fitting.before.clone();
        }
        sounds.play(if back { "ui_no" } else { "ui_yes" });
        next.set(match play.intro_seen {
            true => Mode::World,
            false if back => Mode::Title,
            false => Mode::Story,
        });
        return;
    }
    let sideways = controls.just_pressed(Control::Right) as i32 - controls.just_pressed(Control::Left) as i32;
    if !taken && sideways == 0 {
        return;
    }
    match Part::ALL.get(list.row) {
        Some(&part) => {
            let pointed = swatches.iter().find(|(_, node, transform)| part.is_colour() && mouse.just_pressed(MouseButton::Left) && is_under(&window, node, transform));
            match pointed {
                Some((swatch, ..)) => play.look.set(part, swatch.0),
                None => play.look.turn(part, if sideways == 0 { 1 } else { sideways }, all_hairs),
            }
        }
        None if taken => {
            let all_hairs = play.knows_how(Perk::ManyFaces);
            play.look.surprise(&mut fitting.rng, all_hairs);
        }
        None => return,
    }
    if !play.look.is_secret() || play.knows_how(Perk::ManyFaces) {
        fitting.before = play.look.clone();
    }
    sounds.play("ui_yes");
}

fn draw(mut commands: Commands, ui: Ui, play: Res<Play>, rows: Single<(Entity, Ref<Rows>)>) {
    if !play.is_changed() && !rows.1.is_added() {
        return;
    }
    let look = &play.look;
    commands.entity(rows.0).despawn_children().with_children(|panel| {
        panel.spawn((ui.text(if play.intro_seen { tr!("mirror-again") } else { tr!("mirror-first") }, 38.0, CREAM), Node { margin: px(10).bottom(), ..default() }));
        for (i, part) in Part::ALL.into_iter().enumerate() {
            ui.row(panel, i).insert(Node { align_items: AlignItems::Center, padding: UiRect::axes(px(12), px(5)), height: px(46), ..default() }).with_children(|row| {
                row.spawn((ui.text(look.title(part), 28.0, SOFT), Node { width: px(176), ..default() }));
                if !part.is_colour() {
                    row.spawn(ui.text("<", 28.0, SOFT));
                    row.spawn((Node { flex_grow: 1.0, justify_content: JustifyContent::Center, ..default() }, children![ui.text(look.name(part), 30.0, CREAM)]));
                    row.spawn(ui.text(">", 28.0, SOFT));
                    return;
                }
                for choice in 0..part.len() {
                    let [r, g, b] = part.colour(choice).expect("it is a colour");
                    let picked = choice == look.get(part);
                    let node = Node { width: px(36), height: px(32), border: px(if picked { 4 } else { 2 }).all(), margin: px(1).horizontal(), ..default() };
                    row.spawn((Swatch(choice), node, BackgroundColor(Color::srgb_u8(r, g, b)), BorderColor::all(if picked { GOLD } else { INK })));
                }
            });
        }
        for (i, what) in [(SURPRISE, tr!("mirror-surprise")), (DONE, if play.intro_seen { tr!("mirror-done") } else { tr!("mirror-done-first") })] {
            ui.row(panel, i).with_children(|row| {
                row.spawn(ui.text(what, 30.0, GOLD));
                row.spawn(spacer());
            });
        }
        let secret = look.is_secret() && !play.knows_how(Perk::ManyFaces);
        let note = if secret { tr!("mirror-secret", hair = look.name(Part::Hair), skill = Perk::ManyFaces.name()) } else { tr!("keys-mirror").into() };
        panel.spawn((ui.text(note, 22.0, if secret { GOLD } else { SOFT }), Node { margin: px(10).top(), ..default() }));
    });
}

fn pose(time: Res<Time<Real>>, sheets: Res<Sheets>, mut fitting: ResMut<Fitting>, mut reflection: Single<&mut ImageNode, With<Reflection>>) {
    fitting.age = (fitting.age + time.delta_secs()) % SHOW.iter().map(|s| s.1).sum::<f32>();
    let mut age = fitting.age;
    let (tag, _) = SHOW.into_iter().find(|&(_, long)| { age -= long; age < 0.0 }).unwrap_or(SHOW[0]);
    let long = SHOW.iter().find(|s| s.0 == tag).map_or(0.0, |s| s.1);
    let index = sheets.frame("player", tag, age + long);
    if let Some(atlas) = &mut reflection.texture_atlas
        && atlas.index != index
    {
        atlas.index = index;
    }
}
