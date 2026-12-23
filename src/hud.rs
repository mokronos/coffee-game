//! What is shown over the valley while walking around.

use bevy::prelude::*;
use coffee_sim::{beans::Variety, material::Material, skills::Which};

use crate::{
    Mode, Play,
    chart::Minimap,
    guests::{Guest, Phase},
    interact::Offer,
    games::CLOSE,
    player::Player,
    settings::Settings,
    ui::{CREAM, GOLD, INK, SHADE, SOFT, Ui, bean_icon, roast_icon, seed_icon, set_text},
    world::{Map, SpotKind},
};

/// The next useful thing to do, and where.
#[derive(Resource, Default)]
pub struct Goal {
    text: &'static str,
    /// Nothing while the arrow is switched off.
    pub at: Option<Vec2>,
}

#[derive(Component)]
struct Hud;
#[derive(Component)]
struct Clock;
#[derive(Component)]
struct ClockIcon;
#[derive(Component)]
struct Coins;
#[derive(Component)]
struct Prompt;
#[derive(Component)]
struct PromptPanel;
#[derive(Component)]
struct Advice;
#[derive(Component)]
struct AdvicePanel;
#[derive(Component)]
struct Bags;
#[derive(Component)]
struct Tickets;
/// The name of the place you walk into.
#[derive(Component, Default)]
struct Banner(f32);
#[derive(Component)]
struct FirstVisit;
/// Points that wait to be spent.
#[derive(Component)]
struct Unspent;

const BANNER_SECONDS: f32 = 3.2;
const FIRST_SECONDS: f32 = 5.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<Goal>().add_systems(PostStartup, build).add_systems(Update, (aim, show, unspent, bags, tickets, announce.run_if(in_state(Mode::World)), hide));
}

fn build(mut commands: Commands, ui: Ui) {
    let corner = |node: Node| Node { position_type: PositionType::Absolute, align_items: AlignItems::Center, column_gap: px(10), padding: UiRect::axes(px(26), px(16)), ..node };
    commands.spawn((Hud, ui.frame(false), corner(Node { top: px(14), left: px(14), ..default() }))).with_children(|panel| {
        panel.spawn((ClockIcon, ui.icon("sun", 2.0)));
        panel.spawn((Clock, ui.text("", 32.0, CREAM)));
        panel.spawn((Unspent, Node { align_items: AlignItems::Center, column_gap: px(6), margin: px(10).left(), display: Display::None, ..default() })).with_children(|row| {
            row.spawn(ui.tagged("emblem", "tree", 2.0));
            row.spawn(ui.text("", 28.0, GOLD));
        });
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
    commands.spawn((Hud, AdvicePanel, Node { position_type: PositionType::Absolute, top: px(92), left: px(18), max_width: px(440), padding: UiRect::axes(px(14), px(6)), ..default() }, BackgroundColor(SHADE), children![(Advice, ui.text("", 25.0, CREAM))]));
    commands.spawn((Hud, Node { position_type: PositionType::Absolute, bottom: px(26), width: percent(100), justify_content: JustifyContent::Center, ..default() })).with_children(|row| {
        row.spawn((PromptPanel, ui.frame(false), Node { padding: UiRect::axes(px(30), px(16)), ..default() })).with_child((Prompt, ui.text("", 32.0, CREAM)));
    });
    commands.spawn((
        Hud,
        Node { position_type: PositionType::Absolute, bottom: px(14), left: px(18), padding: UiRect::axes(px(12), px(4)), ..default() },
        BackgroundColor(SHADE),
        children![ui.text("E use    J notebook    K skills    M map    B furnish    Esc menu", 22.0, SOFT)],
    ));
    commands.spawn((Hud, Node { position_type: PositionType::Absolute, top: px(150), width: percent(100), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() })).with_children(|column| {
        column.spawn((Banner::default(), ui.text("", 54.0, Color::NONE), TextShadow { offset: Vec2::splat(4.0), color: Color::NONE }));
        let back = (Node { padding: UiRect::axes(px(16), px(5)), ..default() }, BackgroundColor(Color::NONE));
        column.spawn(back).with_child((FirstVisit, ui.text("", 27.0, Color::NONE)));
    });
}

fn hide(mode: Res<State<Mode>>, goal: Res<Goal>, mut parts: Query<(&mut Visibility, Has<Tickets>, Has<AdvicePanel>), Or<(With<Hud>, With<Minimap>)>>) {
    let working = **mode == Mode::Bench || CLOSE.contains(&mode);
    for (mut visibility, tickets, advice) in &mut parts {
        let visible = **mode == Mode::World && !(advice && goal.text.is_empty()) || tickets && working;
        visibility.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
    }
}

fn aim(play: Res<Play>, map: Res<Map>, settings: Res<Settings>, guests: Query<&Guest>, mut goal: ResMut<Goal>) {
    if !settings.arrow {
        *goal = Goal::default();
        return;
    }
    let spot = |kind| Some(map.spot(kind, 0).stand());
    let (text, at) = if let Some(guest) = guests.iter().find(|g| g.phase == Phase::Ordering) {
        ("Someone is waiting at the counter. Take their order.", Some(guest.at))
    } else if play.cup.is_some() {
        (play.next_step().text, guests.iter().find(|g| g.phase == Phase::Waiting).map(|g| g.at))
    } else if guests.iter().any(Guest::has_ordered) && play.pantry.count(|f| matches!(f, coffee_sim::beans::Form::Roasted(_))) > 0 {
        ("Make the coffee on the ticket at your coffee bench.", spot(SpotKind::Brew))
    } else {
        let step = play.next_step();
        (step.text, step.place.map(|place| map.place(place)))
    };
    goal.text = text;
    goal.at = at;
}

fn announce(
    time: Res<Time>,
    map: Res<Map>,
    mut play: ResMut<Play>,
    player: Single<&Player>,
    banner: Single<(&mut Banner, &mut Text, &mut TextColor, &mut TextShadow), Without<FirstVisit>>,
    note: Single<(&mut Text, &mut TextColor, &ChildOf), With<FirstVisit>>,
    mut backs: Query<&mut BackgroundColor>,
    mut last: Local<Option<&'static str>>,
) {
    let (mut banner, mut name, mut color, mut shadow) = banner.into_inner();
    let (mut note, mut note_color, back) = note.into_inner();
    if let Some(area) = map.area(player.at)
        && *last != Some(area.name)
    {
        *last = Some(area.name);
        name.0 = area.name.into();
        let first = play.visit(area.name);
        note.0 = if first { "You have never been here before. The great tree grows a little." } else { "" }.into();
        banner.0 = if first { FIRST_SECONDS } else { BANNER_SECONDS };
    }
    if banner.0 <= 0.0 {
        return;
    }
    let whole = if note.0.is_empty() { BANNER_SECONDS } else { FIRST_SECONDS };
    banner.0 -= time.delta_secs();
    let alpha = (banner.0.min(whole - banner.0) * 1.6).clamp(0.0, 1.0);
    (color.0, note_color.0) = (CREAM.with_alpha(alpha), GOLD.with_alpha(alpha));
    shadow.color = INK.with_alpha(alpha);
    if let Ok(mut back) = backs.get_mut(back.parent()) {
        back.0 = if note.0.is_empty() { Color::NONE } else { SHADE.with_alpha(0.62 * alpha) };
    }
}

fn unspent(play: Res<Play>, row: Single<(&mut Node, &Children), With<Unspent>>, mut texts: Query<&mut Text>) {
    let (mut node, children) = row.into_inner();
    let points: u32 = Which::all().map(|w| play.skills.points(w)).sum();
    let display = if points > 0 { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
    if let Some(mut text) = children.last().and_then(|&child| texts.get_mut(child).ok()) {
        set_text(&mut text, format!("K  {points}"));
    }
}

type Label<'w, 's, T> = Single<'w, 's, &'static mut Text, (With<T>, Without<Hud>)>;

fn show(
    play: Res<Play>,
    offer: Res<Offer>,
    goal: Res<Goal>,
    ui: Ui,
    mut texts: ParamSet<(Label<Clock>, Label<Coins>, Label<Prompt>, Label<Advice>)>,
    mut icon: Single<&mut ImageNode, With<ClockIcon>>,
    mut prompt: Single<&mut Visibility, With<PromptPanel>>,
    mut rolling: Local<f32>,
) {
    // The clock jumps in steps of ten minutes, which reads calmer.
    let minutes = (play.hour * 6.0) as u32 * 10;
    let sign = if play.open { "   Open" } else { "" };
    set_text(&mut texts.p0(), format!("Day {}   {}:{:02}{sign}", play.day, minutes / 60 % 24, minutes % 60));
    // Coins count up instead of jumping.
    let coins = play.coins as f32;
    *rolling += ((coins - *rolling) * 0.12).clamp(-40.0, 40.0);
    if (coins - *rolling).abs() < 0.6 {
        *rolling = coins;
    }
    set_text(&mut texts.p1(), format!("{}", rolling.round()));
    set_text(&mut texts.p2(), format!("E   {}", offer.label));
    set_text(&mut texts.p3(), goal.text);
    prompt.set_if_neq(if offer.action.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    let wanted = ui.sheets.atlas("icons", if (6.0..19.0).contains(&play.hour) { "sun" } else { "moon" }).index;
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
    rows.extend(Material::ALL.into_iter().filter(|&m| play.materials(m) > 0).map(|m| (m.id().to_string(), play.materials(m).to_string())));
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
