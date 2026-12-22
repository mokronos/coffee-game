use bevy::prelude::*;
use coffee_sim::{beans::Variety, guests::Drink};

use crate::{
    Mode, Play,
    guests::{Guest, Phase},
    interact::Offer,
    ui::{CREAM, GOLD, SOFT, Ui, bean_icon, roast_icon, seed_icon, set_text},
};

const SHADE: Color = Color::srgba(0.169, 0.102, 0.141, 0.62);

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
struct Bags;
#[derive(Component)]
struct Tickets;

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, build).add_systems(Update, (show, bags, tickets, hide));
}

fn build(mut commands: Commands, ui: Ui) {
    let corner = |node: Node| Node { position_type: PositionType::Absolute, align_items: AlignItems::Center, column_gap: px(10), padding: UiRect::axes(px(26), px(16)), ..node };
    commands.spawn((Hud, ui.frame(false), corner(Node { top: px(14), left: px(14), ..default() }))).with_children(|panel| {
        panel.spawn((ClockIcon, ui.icon("sun", 2.0)));
        panel.spawn((Clock, ui.text("", 32.0, CREAM)));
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
    commands.spawn((Hud, Node { position_type: PositionType::Absolute, top: px(92), left: px(18), max_width: px(440), padding: UiRect::axes(px(14), px(6)), ..default() }, BackgroundColor(SHADE), children![(Advice, ui.text("", 25.0, CREAM))]));
    commands.spawn((Hud, Node { position_type: PositionType::Absolute, bottom: px(26), width: percent(100), justify_content: JustifyContent::Center, ..default() })).with_children(|row| {
        row.spawn((PromptPanel, ui.frame(false), Node { padding: UiRect::axes(px(30), px(16)), ..default() })).with_child((Prompt, ui.text("", 32.0, CREAM)));
    });
    commands.spawn((
        Hud,
        Node { position_type: PositionType::Absolute, bottom: px(14), left: px(18), padding: UiRect::axes(px(12), px(4)), ..default() },
        BackgroundColor(SHADE),
        children![ui.text("WASD walk   Shift sprint   Space dash   E use", 22.0, SOFT)],
    ));
}

fn hide(mode: Res<State<Mode>>, mut parts: Query<&mut Visibility, With<Hud>>) {
    let visible = matches!(**mode, Mode::World);
    for mut visibility in &mut parts {
        visibility.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
    }
}

type Label<'w, 's, T> = Single<'w, 's, &'static mut Text, (With<T>, Without<Hud>)>;

fn show(
    play: Res<Play>,
    offer: Res<Offer>,
    guests: Query<&Guest>,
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
    let advice = if guests.iter().any(|g| g.phase == Phase::Ordering) {
        "Someone is waiting at the counter. Take their order."
    } else if play.cup.is_none() && guests.iter().any(Guest::has_ordered) {
        "Make the coffee on the ticket at the espresso machine."
    } else {
        play.advice()
    };
    set_text(&mut texts.p3(), advice);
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
    rows.extend(play.pantry.iter().map(|b| (bean_icon(b), format!("{}", b.amount))));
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
                ticket.spawn(ui.icon(if taste.drink == Drink::Latte { "latte" } else { "espresso" }, 2.0));
                ticket.spawn(ui.icon(&roast_icon(taste.roast), 2.0));
            });
        }
    });
    *last = faces;
}
