//! What is shown over the valley while walking around.

use bevy::prelude::*;
use coffee_text::tr;
use coffee_sim::{beans::Variety, guide::Place, material::Material, weather::Sky};

use crate::{
    Mode, Play,
    chart::Minimap,
    guests::{Guest, Phase},
    games::CLOSE,
    player::Player,
    settings::Settings,
    ui::{CREAM, GOLD, SHADE, SOFT, Ui, bean_icon, roast_icon, seed_icon, set_text},
    weather::Air,
    world::{Map, SpotKind},
};

/// The next useful thing to do, and where.
#[derive(Resource, Default)]
pub struct Goal {
    pub text: &'static str,
    /// Nothing while the arrow is switched off.
    pub at: Option<Vec2>,
}

/// Only seen while walking around.
#[derive(Component)]
pub struct Hud;
#[derive(Component)]
struct Clock;
#[derive(Component)]
struct ClockIcon;
#[derive(Component)]
struct Coins;
#[derive(Component)]
struct Advice;
#[derive(Component)]
struct AdvicePanel;
#[derive(Component)]
struct Bags;
#[derive(Component)]
struct Tickets;
/// What does somebody good right now.
#[derive(Component)]
struct Boons;

/// How long the next step can be read before only the arrow shows it.
const ADVICE_SECONDS: f32 = 9.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<Goal>().add_systems(PostStartup, build).add_systems(Update, (aim, show, boons, bags, tickets, advise.run_if(in_state(Mode::World)), hide));
}

fn build(mut commands: Commands, ui: Ui) {
    let corner = |node: Node| Node { position_type: PositionType::Absolute, align_items: AlignItems::Center, column_gap: px(10), padding: UiRect::axes(px(26), px(16)), ..node };
    let edge = Node { position_type: PositionType::Absolute, bottom: px(2), left: px(4), ..default() };
    commands.spawn((ui.text(concat!("v", env!("CARGO_PKG_VERSION")), 16.0, SOFT.with_alpha(0.45)), edge, GlobalZIndex(30)));
    commands.spawn((Hud, ui.frame(false), corner(Node { top: px(14), left: px(14), ..default() }))).with_children(|panel| {
        panel.spawn((ClockIcon, ui.icon("sun", 2.0)));
        panel.spawn((Clock, ui.text("", 32.0, CREAM)));
        panel.spawn((Boons, Node { align_items: AlignItems::Center, column_gap: px(4), ..default() }));
    });
    commands.spawn((Hud, ui.frame(false), corner(Node { top: px(14), right: px(14), ..default() }))).with_children(|panel| {
        panel.spawn(ui.icon("coin", 2.0));
        panel.spawn((Coins, ui.text("", 34.0, GOLD)));
    });
    commands.spawn((
        Hud,
        Bags,
        Node { position_type: PositionType::Absolute, top: px(90), right: px(20), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(2), padding: UiRect::axes(px(10), px(6)), ..default() },
        BackgroundColor(SHADE),
    ));
    commands.spawn((
        Hud,
        Tickets,
        Node { position_type: PositionType::Absolute, top: px(14), left: px(0), width: percent(100), justify_content: JustifyContent::Center, column_gap: px(8), ..default() },
    ));
    commands.spawn((Hud, AdvicePanel, Node { position_type: PositionType::Absolute, top: px(92), left: px(18), max_width: px(440), padding: UiRect::axes(px(14), px(6)), ..default() }, BackgroundColor(SHADE), children![(Advice, ui.text("", 22.0, CREAM))]));
}

fn hide(mode: Res<State<Mode>>, goal: Res<Goal>, map: Res<Map>, player: Single<&Player>, mut parts: Query<(&mut Visibility, Has<Tickets>, Has<AdvicePanel>, Has<Minimap>), Or<(With<Hud>, With<Minimap>)>>) {
    let working = **mode == Mode::Bench || CLOSE.contains(&mode);
    let inside = map.is_inside(player.at);
    for (mut visibility, tickets, advice, minimap) in &mut parts {
        let visible = **mode == Mode::World && !(advice && goal.text.is_empty()) && !(minimap && inside) || tickets && working;
        visibility.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn aim(play: Res<Play>, map: Res<Map>, settings: Res<Settings>, guests: Query<&Guest>, player: Single<&Player>, mut goal: ResMut<Goal>) {
    if !settings.arrow {
        *goal = Goal::default();
        return;
    }
    let spot = |kind| Some(map.spot(kind, 0).stand());
    let (text, at) = if let Some(guest) = guests.iter().find(|g| g.phase == Phase::Ordering) {
        (tr!("goal-order"), Some(guest.at))
    } else if play.cup.is_some() {
        (play.next_step().text, guests.iter().find(|g| g.phase == Phase::Waiting).map(|g| g.at))
    } else if guests.iter().any(Guest::has_ordered) && play.pantry.count(|f| matches!(f, coffee_sim::beans::Form::Roasted(_))) > 0 {
        (tr!("goal-brew"), spot(SpotKind::Brew))
    } else {
        let step = play.next_step();
        (step.text, step.place.map(|place| map.place(place)))
    };
    goal.text = text;
    // From the cottage everything starts at its door, except for the bed.
    goal.at = at.map(|at| match map.is_inside(player.at) {
        true if at == map.place(Place::Home) => map.spot(SpotKind::WaterBed, 0).stand(),
        true => map.spot(SpotKind::Way, 0).stand(),
        false => at,
    });
}

/// The next step fades once it has been there to read.
fn advise(time: Res<Time<Real>>, goal: Res<Goal>, panel: Single<(&mut BackgroundColor, &Children), With<AdvicePanel>>, mut colors: Query<&mut TextColor>, mut last: Local<&'static str>, mut left: Local<f32>) {
    if *last != goal.text {
        *last = goal.text;
        *left = ADVICE_SECONDS;
    }
    *left = (*left - time.delta_secs()).max(0.0);
    let alpha = left.min(1.0);
    let (mut back, children) = panel.into_inner();
    back.set_if_neq(BackgroundColor(SHADE.with_alpha(0.62 * alpha)));
    if let Some(mut color) = children.first().and_then(|&child| colors.get_mut(child).ok()) {
        color.set_if_neq(TextColor(CREAM.with_alpha(alpha)));
    }
}

fn boons(mut commands: Commands, play: Res<Play>, ui: Ui, row: Single<Entity, With<Boons>>, mut last: Local<Vec<&'static str>>) {
    let now: Vec<&'static str> = play.boons().iter().map(|(boon, _)| boon.icon()).collect();
    if *last != now {
        commands.entity(*row).despawn_children().with_children(|row| now.iter().for_each(|icon| _ = row.spawn(ui.icon(icon, 2.0))));
        *last = now;
    }
}

fn sky_icon(sky: &Sky, hour: f32) -> &'static str {
    match sky {
        s if s.thunder > 0.3 => "stormy",
        s if s.rainbow > 0.3 => "rainbow",
        s if s.rain > 0.1 => "rainy",
        s if s.fog > 0.4 => "foggy",
        s if s.wind > 0.5 => "windy",
        s if s.cloud > 0.5 => "cloudy",
        _ if !(6.0..19.0).contains(&hour) => "moon",
        s if s.heat > 0.4 => "hot",
        s if s.fluff > 0.4 => "fluffy",
        _ => "sun",
    }
}

type Label<'w, 's, T> = Single<'w, 's, &'static mut Text, (With<T>, Without<Hud>)>;

fn show(
    play: Res<Play>,
    goal: Res<Goal>,
    air: Res<Air>,
    ui: Ui,
    mut texts: ParamSet<(Label<Clock>, Label<Coins>, Label<Advice>)>,
    mut icon: Single<&mut ImageNode, With<ClockIcon>>,
    mut rolling: Local<f32>,
) {
    // The clock jumps in steps of ten minutes, which reads calmer.
    let minutes = (play.hour * 6.0) as u32 * 10;
        let clock = format!("{}:{:02}", minutes / 60 % 24, minutes % 60);
        set_text(&mut texts.p0(), if play.open { tr!("clock-open", day = play.day, time = &*clock) } else { tr!("clock", day = play.day, time = clock) });
    // Coins count up instead of jumping.
    let coins = play.coins as f32;
    *rolling += ((coins - *rolling) * 0.12).clamp(-40.0, 40.0);
    if (coins - *rolling).abs() < 0.6 {
        *rolling = coins;
    }
    set_text(&mut texts.p1(), format!("{}", rolling.round()));
    set_text(&mut texts.p2(), goal.text);
    let wanted = ui.sheets.atlas("icons", sky_icon(&air.sky, play.hour)).index;
    if let Some(atlas) = &mut icon.texture_atlas
        && atlas.index != wanted
    {
        atlas.index = wanted;
    }
}

fn bags(mut commands: Commands, play: Res<Play>, ui: Ui, bags: Single<Entity, With<Bags>>, mut last: Local<Option<Vec<(String, String)>>>) {
    let mut rows = vec![("milk".to_string(), play.milk.to_string())];
    rows.extend(Variety::ALL.into_iter().filter(|&v| play.seeds(v) > 0).map(|v| (seed_icon(v), play.seeds(v).to_string())));
    rows.push(("charm".into(), format!("{:.0}", play.charm())));
    rows.extend(play.pantry.iter().map(|b| (bean_icon(b), format!("{}", b.amount))));
    rows.extend(Material::ALL.into_iter().filter(|&m| play.carried(m) > 0).map(|m| (m.id().to_string(), play.carried(m).to_string())));
    if last.as_ref() == Some(&rows) {
        return;
    }
    commands.entity(*bags).despawn_children().with_children(|column| {
        for (icon, amount) in &rows {
            column.spawn(Node { align_items: AlignItems::Center, column_gap: px(8), ..default() }).with_children(|row| {
                row.spawn((ui.text(amount, 28.0, CREAM), TextShadow::default()));
                row.spawn(ui.icon(icon, 2.0));
            });
        }
    });
    *last = Some(rows);
}

fn tickets(mut commands: Commands, ui: Ui, guests: Query<&Guest>, tickets: Single<Entity, With<Tickets>>, mut last: Local<Vec<usize>>) {
    let mut waiting: Vec<&Guest> = guests.iter().filter(|g| g.has_ordered()).collect();
    waiting.sort_by(|a, b| b.waited.total_cmp(&a.waited));
    let faces: Vec<usize> = waiting.iter().map(|g| g.face()).collect();
    if *last == faces {
        return;
    }
    commands.entity(*tickets).despawn_children().with_children(|row| {
        for guest in waiting {
            let taste = guest.taste();
            row.spawn((ui.frame(true), Node { padding: UiRect::axes(px(20), px(14)), align_items: AlignItems::Center, column_gap: px(4), ..default() })).with_children(|ticket| {
                ticket.spawn(ui.face(guest.face(), 2.0));
                ticket.spawn(ui.icon(taste.drink.icon(), 2.0));
                if taste.drink.has_roast() {
                    ticket.spawn(ui.icon(&roast_icon(taste.roast), 2.0));
                }
            });
        }
    });
    *last = faces;
}
