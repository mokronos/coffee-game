//! The roaster with its drum cut open: lay wood on the fire, blow it up with the bellows, keep the beans tumbling, and open the door at the right colour.

use std::f32::consts::TAU;

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    beans::{Form, RoastLevel, Variety},
    gear::{self, FUELS},
    material::Material,
    roast::{CORNER, CRANK, DRUM, News, Roast, SIZE, Sheet, TRAY, target},
    skills::Perk,
};

use super::{
    Outcome, Overlay, approach, cover, has_arrived, open_overlay, outcome,
    scene::{Hands, Remarks, at, canvas, footer, stage},
};
use crate::{
    Eye, Mode, Play,
    controls::Control,
    fx::{Fx, Puff},
    player::Focus,
    sound::Loops,
    ui::Ui,
    world::{Map, SpotKind},
};

/// The hand wheel, and how far out its knob sits.
const WHEEL: (f32, f32, f32) = (104.0, 158.0, 24.0);

#[derive(Resource)]
struct Roasting {
    roast: Roast,
    variety: Variety,
    crank: f32,
    bellows: f32,
    quiet: f32,
    spark: f32,
    cracks: (u32, u32),
    scorched: f32,
    fuel: Material,
}

#[derive(Resource)]
struct Drum(Handle<Image>);

#[derive(Component, Clone, Copy)]
enum Part {
    Crank,
    Knob,
    Bellows,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| commands.insert_resource(Drum(canvas(&mut images, SIZE[0], SIZE[1]))))
        .add_systems(OnEnter(Mode::Roast), enter)
        .add_systems(Update, (cover, open).run_if(in_state(Mode::Roast)).run_if(has_arrived))
        .add_systems(Update, (roast.run_if(not(any_with_component::<Outcome>)), show).chain().run_if(in_state(Mode::Roast)).run_if(any_with_component::<Overlay>));
}

fn enter(mut commands: Commands, time: Res<Time>, play: Res<Play>, map: Res<Map>, mut focus: ResMut<Focus>, mut fx: Fx, mut next: ResMut<NextState<Mode>>) {
    let Some(stack) = play.pantry.stacks(|f| f == Form::Green).first().copied() else {
        next.set(Mode::World);
        return;
    };
    approach(&mut commands, &time, &mut focus, map.spot(SpotKind::Roast, 0).at() + Vec2::new(4.0, -18.0));
    let drum = play.gear(gear::Part::Drum);
    let sheet = Sheet { bulk: gear::bulk(drum) + play.knows_how(Perk::HeavyDrum) as u8 as f32, limits: gear::limits(drum) };
    let seed = 1 + fx.dice.0.index(10_000) as u64;
    let roast = Roast::new(seed, sheet, play.knows_how(Perk::CoolingTray));
    commands.insert_resource(Roasting { roast, variety: stack.variety, crank: 0.12, bellows: 0.0, quiet: 0.0, spark: 0.0, cracks: (0, 0), scorched: 0.0, fuel: next_fuel(&play, None) });
}

/// The fuel after this one that there is any of.
fn next_fuel(play: &Play, last: Option<Material>) -> Material {
    let from = last.and_then(|last| FUELS.iter().position(|&f| f == last)).map_or(0, |i| i + 1);
    (0..FUELS.len()).map(|k| FUELS[(from + k) % FUELS.len()]).find(|&f| play.materials(f) > 0).unwrap_or(Material::Wood)
}

fn open(mut commands: Commands, ui: Ui, drum: Res<Drum>, game: Res<Roasting>, camera: Single<Entity, With<Eye>>) {
    open_overlay(&mut commands, *camera, Mode::Roast).with_children(|scene| {
        scene.spawn((ui.sheets.still("roast_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        for (level, x) in RoastLevel::ALL.into_iter().zip([8.0, 46.0, 84.0]) {
            scene.spawn((ui.sheets.tagged("roast_jar", level.name()), Anchor::TOP_LEFT, at(x, 40.0, 1.0)));
            if level == game.variety.best_roast() {
                scene.spawn((ui.sheets.still("roast_ribbon", 0), Anchor::TOP_LEFT, at(x, 48.0, 1.5)));
            }
        }
        scene.spawn((Part::Bellows, ui.sheets.still("roast_bellows", 0), Anchor::TOP_LEFT, at(34.0, 196.0, 1.0)));
        scene.spawn((Part::Crank, ui.sheets.still("roast_crank", 0), at(WHEEL.0 + 0.5, WHEEL.1 + 0.5, 2.0)));
        scene.spawn((Part::Knob, ui.sheets.still("roast_knob", 0), at(WHEEL.0, WHEEL.1, 2.5)));
        scene.spawn((Sprite::from_image(drum.0.clone()), Anchor::TOP_LEFT, at(CORNER[0], CORNER[1], 3.0)));
        scene.spawn((ui.sheets.still("roast_rim", 0), Anchor::TOP_LEFT, at(330.0, 222.0, 4.0)));
    });
    stage(&mut commands, Mode::Roast)
        .with_children(|stage| footer(stage, &ui, "W or right mouse: lay on fuel    Q: other fuel    Hold Space or left mouse: bellows    A/D or mouse: drum speed    E: open the door    Esc: back"));
}

fn roast(
    time: Res<Time>,
    hands: Hands,
    ui: Ui,
    mut game: ResMut<Roasting>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut remarks: Remarks,
    mut loops: ResMut<Loops>,
    mut fx: Fx,
) {
    let dt = time.delta_secs();
    let game = &mut *game;
    if game.roast.time == 0.0 {
        remarks.say(&format!("{} is best as a {} roast. That is the jar with the ribbon.", game.variety.name(), game.variety.best_roast().name()));
        game.quiet = 3.0;
    }
    if hands.keys.just_pressed(Control::Back) {
        if game.roast.done() < 0.05 {
            sweep(&mut play, &game.roast);
            next.set(Mode::World);
            return;
        }
        remarks.say("The beans are hot already. Open the door with E.");
    }
    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) && game.roast.open.is_none() && game.roast.ruined.is_none() {
        if game.roast.can_stop() {
            game.roast.drop_beans();
            fx.sounds.play("kiln_open");
        } else {
            remarks.say("Still grassy. Nobody would drink that.");
        }
    }
    if hands.keys.just_pressed(Control::Swap) {
        game.fuel = next_fuel(&play, Some(game.fuel));
        remarks.say(&format!("{}: {} left.", game.fuel.name(), play.materials(game.fuel)));
        game.quiet = 2.0;
    }
    if (hands.keys.just_pressed(Control::Up) || hands.mouse.just_pressed(MouseButton::Right)) && game.roast.ruined.is_none() {
        lay(game, &mut play, &hands, &mut remarks, &mut fx);
    }
    game.crank = (game.crank + hands.arrows().x * 0.22 * dt).clamp(CRANK.0, CRANK.1);
    if hands.moved() && let Some(pointer) = hands.pointer() {
        game.crank = (CRANK.0 + (CRANK.1 - CRANK.0) * (pointer.x - 60.0) / 360.0).clamp(CRANK.0, CRANK.1);
    }
    let blowing = hands.held() && game.roast.open.is_none();
    let before = game.bellows;
    game.bellows = if blowing { (game.bellows + dt * 1.7) % 1.0 } else { (game.bellows - dt * 3.0).max(0.0) };
    if blowing && (before == 0.0 || before > game.bellows) {
        fx.sounds.play_at("steam_wand", 0.5, 0.6);
    }
    game.roast.advance(dt, blowing, game.crank);
    let roast = &game.roast;
    loops.want("roast_fire", 0.25 + 0.75 * roast.flame.min(1.0));
    loops.want("wheel_spin", (roast.speed * 1.4).min(0.7));

    for news in &roast.news {
        match *news {
            News::FirstCrack([x, y]) | News::SecondCrack([x, y]) => {
                let second = matches!(news, News::SecondCrack(_));
                let count = if second { &mut game.cracks.1 } else { &mut game.cracks.0 };
                *count += 1;
                if *count == 1 {
                    remarks.say(if second { "Second crack! Smoky and dark." } else { "First crack! They pop like corn." });
                    game.quiet = 2.5;
                }
                fx.sounds.play_at("crack", 0.7, if second { 1.35 } else { 1.0 });
                fx.puff(if second { Puff::Smoke } else { Puff::Steam }, hands.over(x, y), 0.0, 1);
            }
            News::LogFell => {
                fx.sounds.play("place");
                fx.puff(Puff::Ember, hands.over(DRUM[0], 236.0), 6.0, 14);
                remarks.say("A log breaks. The fire leaps up!");
                game.quiet = 2.5;
            }
            News::BeltSlips => {
                fx.sounds.play("dull");
                remarks.say("The belt slips. Change the speed more gently.");
                game.quiet = 2.5;
            }
            News::DrumGlows => {
                fx.sounds.play_at("anvil_cold", 0.4, 0.6);
                remarks.say("The drum glows and gets soft! Let the fire rest!");
                game.quiet = 3.0;
            }
            News::DrumMelts([x, y]) => {
                fx.sounds.play("tree_fall");
                fx.shake.0 = 0.7;
                fx.puff(Puff::Ember, hands.over(x, y), 4.0, 40);
                fx.puff(Puff::Smoke, hands.over(x, y), 4.0, 12);
                remarks.say("The drum melts through! Everything falls into the fire.");
                game.quiet = 9.0;
            }
        }
    }
    game.quiet -= dt;
    let scorched = roast.scorched();
    let advice = match () {
        _ if roast.open.is_some() || roast.ruined.is_some() => None,
        _ if roast.flame < 0.12 && roast.done() < 0.4 => Some("The fire is dying. Lay some wood on it."),
        _ if roast.done() > 1.1 => Some("That is charcoal. Get them out!"),
        _ if roast.clinging() > 0.12 => Some("They cling to the wall. Turn slower."),
        _ if scorched > game.scorched => Some(if roast.speed < 0.17 { "They lie on hot iron and scorch. Turn faster!" } else { "The wall is far too hot. Let the fire rest!" }),
        _ => None,
    };
    if let Some(advice) = advice.filter(|_| game.quiet < 0.0) {
        remarks.say(advice);
        game.quiet = 3.5;
    }
    if scorched > game.scorched {
        game.scorched = scorched;
        fx.puff(Puff::Smoke, hands.over(DRUM[0] + 20.0, DRUM[1] + 50.0), 0.0, 1);
    }
    game.spark += dt * (1.0 + 7.0 * roast.flame);
    while game.spark > 1.0 {
        game.spark -= 1.0;
        let side = fx.dice.0.range(-60.0, 60.0);
        fx.puff(Puff::Ember, hands.over(DRUM[0] + side, 238.0), 6.0, 1);
    }

    #[cfg(feature = "dev")]
    fx.commands.insert_resource(crate::demo::Eyes(roast.air, roast.done() > target(RoastLevel::Medium) - 0.1, (roast.speed * 60.0) as usize));

    if roast.ruined.is_some_and(|t| t > 2.6) {
        lose(game, &mut play, &ui, &mut fx);
    } else if roast.is_done() || roast.done() > 1.35 {
        finish(game, &mut play, &ui, &hands, &mut fx);
    }
}

fn lay(game: &mut Roasting, play: &mut Play, hands: &Hands, remarks: &mut Remarks, fx: &mut Fx) {
    if !game.roast.has_room() {
        fx.sounds.play("dull");
        remarks.say("There is no room for more under the drum.");
        return;
    }
    if play.materials(game.fuel) == 0 {
        game.fuel = next_fuel(play, None);
    }
    if !play.stoke(game.fuel) {
        fx.sounds.play("dull");
        remarks.say("Nothing left to burn. Wood lies around in the valley, and every tree is full of it.");
        return;
    }
    let damp = game.roast.lay(game.fuel).wet > 0.5;
    fx.sounds.play("place");
    fx.puff(Puff::Ember, hands.over(DRUM[0], 236.0), 6.0, 10);
    if damp {
        fx.puff(Puff::Steam, hands.over(DRUM[0], 232.0), 6.0, 8);
        remarks.say("This one is damp. It has to dry before it burns.");
    } else {
        remarks.say(&format!("{} goes in. {} left.", game.fuel.name(), play.materials(game.fuel)));
    }
    game.quiet = 2.5;
}

fn sweep(play: &mut Play, roast: &Roast) {
    let (ash, charcoal) = roast.leftovers();
    play.sweep_roaster(ash, charcoal);
}

/// The drum is gone, and with it the beans.
fn lose(game: &Roasting, play: &mut Play, ui: &Ui, fx: &mut Fx) {
    sweep(play, &game.roast);
    play.roast(game.variety, game.roast.level(), 0.0, 1.0);
    let after = match play.melt_drum() {
        Some(gear) => format!("All the {} ran into the ash. You scraped it together, and it lies in your store. At the forge it can become a new drum. Until then the old zinc one has to do.", gear.metal.name().to_lowercase()),
        None => "The old zinc drum has a hole now. A brick, some clay or a stone will close it. A drum of copper, iron or skystone would stand much more heat.".to_string(),
    };
    outcome(&mut fx.commands, ui, Mode::Roast, None, "The drum has melted", 0.0, &format!("{after} The beans burned to charcoal."));
}

fn finish(game: &Roasting, play: &mut Play, ui: &Ui, hands: &Hands, fx: &mut Fx) {
    let roast = &game.roast;
    let (level, burnt) = (roast.level(), roast.burnt());
    let score = play.roast(game.variety, level, roast.score(), burnt);
    sweep(play, roast);
    fx.puff(Puff::Steam, hands.over((TRAY.left + TRAY.right) / 2.0, TRAY.bottom - 6.0), 0.0, 10);
    let off = roast.done() - target(level);
    let mut why = vec![match () {
        _ if roast.done() > 1.1 => "Rather black. Open the door earlier next time.".to_string(),
        _ if off.abs() < 0.045 => format!("Just the colour of a {} roast.", level.name()),
        _ if off < 0.0 => format!("A little pale for a {} roast.", level.name()),
        _ => format!("A little dark for a {} roast.", level.name()),
    }];
    if burnt > 0.02 {
        why.push(format!("{:.0}% of the beans are charcoal. The forge will take them.", burnt * 100.0));
    }
    if roast.scorched() > 0.02 {
        why.push(format!("{:.0}% have burnt spots from the hot wall.", roast.scorched() * 100.0));
    }
    if roast.unevenness() > 0.06 {
        why.push("Some are much paler than others, they did not tumble well.".to_string());
    }
    if roast.flat() > 0.2 {
        why.push("They baked for too long over a weak fire and taste a bit flat.".to_string());
    }
    if level != game.variety.best_roast() {
        why.push(format!("{} would like a {} roast better, but some guests ask for this.", game.variety.name(), game.variety.best_roast().name()));
    }
    why.push("Ready for the mill at the cafe.".to_string());
    outcome(&mut fx.commands, ui, Mode::Roast, None, &format!("{} {} roast", game.variety.name(), level.name()), score, &why.join(" "));
}

fn show(game: Res<Roasting>, drum: Res<Drum>, mut images: ResMut<Assets<Image>>, mut parts: Query<(&Part, &mut Sprite, &mut Transform)>) {
    let roast = &game.roast;
    if let Some(pixels) = images.get_mut(&drum.0).as_mut().and_then(|image| image.data.as_mut()) {
        roast.paint(pixels);
    }
    // The hand wheel turns three times as fast as the drum.
    let turn = -(roast.angle * 3.0).rem_euclid(TAU);
    for (part, mut sprite, mut place) in &mut parts {
        let index = match part {
            Part::Crank => ((turn / TAU).rem_euclid(0.25) * 32.0) as usize % 8,
            Part::Knob => {
                place.translation = at((WHEEL.0 + turn.cos() * WHEEL.2).round() + 0.5, (WHEEL.1 - turn.sin() * WHEEL.2).round() + 0.5, 2.5).translation;
                0
            }
            Part::Bellows => ((1.0 - (game.bellows * 2.0 - 1.0).abs()) * 4.99) as usize,
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = index;
        }
    }
}
