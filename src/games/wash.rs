//! The river mill from close up. Water moves everything: raise the gate for more speed, lower the tail board to skim off the skins.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    beans::{Form, Variety},
    skills::Perk,
    wash::{BAND, CHANNEL_BED, CORNER, DRUM, GATE, Kind, Mill, News, PACE, SIZE, TAIL, WHEEL},
};

use super::{
    Outcome, Overlay, approach, cover, has_arrived, open_overlay, outcome,
    scene::{Hands, Remarks, at, canvas, footer, stage},
};
use crate::{
    Mode, Play,
    controls::Control,
    fx::{Fx, Puff},
    player::Focus,
    sound::Loops,
    ui::Ui,
    world::{Map, SpotKind},
};

#[derive(Resource)]
struct Washing {
    mill: Mill,
    variety: Variety,
    gate: f32,
    /// Seconds until the next word of advice.
    quiet: f32,
    spray: f32,
}

#[derive(Resource)]
struct Stream(Handle<Image>);

#[derive(Component, Clone, Copy)]
enum Part {
    Wheel,
    Drum,
    Belt,
    Gate,
    Board,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| commands.insert_resource(Stream(canvas(&mut images, SIZE[0], SIZE[1]))))
        .add_systems(OnEnter(Mode::Wash), enter)
        .add_systems(Update, (cover, open).run_if(in_state(Mode::Wash)).run_if(has_arrived))
        .add_systems(Update, (wash.run_if(not(any_with_component::<Outcome>)), show).chain().run_if(in_state(Mode::Wash)).run_if(any_with_component::<Overlay>));
}

fn enter(mut commands: Commands, time: Res<Time>, play: Res<Play>, map: Res<Map>, mut focus: ResMut<Focus>, mut fx: Fx, mut next: ResMut<NextState<Mode>>) {
    let Some(stack) = play.pantry.stacks(|f| f == Form::Cherry).first().copied() else {
        next.set(Mode::World);
        return;
    };
    approach(&mut commands, &time, &mut focus, map.spot(SpotKind::Wash, 0).at() + Vec2::new(26.0, -26.0));
    let seed = 1 + fx.dice.0.index(10_000) as u64;
    let mill = Mill::new(seed, play.knows_how(Perk::Flywheel), play.knows_how(Perk::FineSieve));
    commands.insert_resource(Washing { mill, variety: stack.variety, gate: 0.0, quiet: 0.0, spray: 0.0 });
}

fn open(mut commands: Commands, ui: Ui, stream: Res<Stream>, camera: Single<Entity, With<Camera2d>>) {
    open_overlay(&mut commands, *camera, Mode::Wash).with_children(|scene| {
        scene.spawn((ui.sheets.still("wash_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((Part::Wheel, ui.sheets.still("wash_wheel", 0), at(WHEEL[0] + 0.5, WHEEL[1] + 0.5, 1.0)));
        scene.spawn((Sprite::from_image(stream.0.clone()), Anchor::TOP_LEFT, at(CORNER[0], CORNER[1], 2.0)));
        scene.spawn((Part::Board, ui.sheets.still("wash_board", 0), Anchor::TOP_LEFT, at(TAIL - 3.0, 190.0, 2.5)));
        scene.spawn((Part::Gate, ui.sheets.still("wash_gate", 0), Anchor::BOTTOM_CENTER, at(GATE + 0.5, 66.0, 2.5)));
        scene.spawn((Part::Drum, ui.sheets.still("wash_drum", 0), at(DRUM[0] + 0.5, DRUM[1] + 0.5, 3.0)));
        scene.spawn((Part::Belt, ui.sheets.still("wash_belt", 0), Anchor::TOP_LEFT, at(WHEEL[0] - 16.0, WHEEL[1] - 18.0, 4.0)));
    });
    stage(&mut commands, Mode::Wash)
        .with_children(|stage| footer(stage, &ui, "W/S or mouse up and down: sluice gate    Hold Space or left mouse: lower the tail board    Esc: back"));
}

fn wash(
    time: Res<Time>,
    hands: Hands,
    ui: Ui,
    mut game: ResMut<Washing>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut remarks: Remarks,
    mut loops: ResMut<Loops>,
    mut fx: Fx,
) {
    let dt = time.delta_secs();
    let game = &mut *game;
    if hands.keys.just_pressed(Control::Back) {
        if !game.mill.is_running() {
            next.set(Mode::World);
            return;
        }
        remarks.say("The cherries are already falling. Finish the batch first.");
    }
    game.gate = (game.gate - hands.arrows().y * 0.8 * dt).clamp(0.0, 1.0);
    if hands.moved() && let Some(pointer) = hands.pointer() {
        game.gate = ((190.0 - pointer.y) / 150.0).clamp(0.0, 1.0);
    }
    let started = game.mill.is_running();
    game.mill.advance(dt, game.gate, hands.held());
    let mill = &game.mill;
    let pace = mill.speed / PACE;
    loops.want("mill_wheel", (0.2 + pace * 0.55).min(1.0));
    loops.want("kettle_pour", mill.gate * 0.5);
    let fast = started && mill.speed > PACE + BAND;
    if fast {
        loops.want("grind", ((mill.speed - PACE - BAND) * 9.0).min(0.8));
    }

    let mouth = hands.over(DRUM[0] + 34.0, DRUM[1] + 32.0);
    let mut advice = None;
    for news in &mill.news {
        match news {
            News::Pulped => fx.sounds.play("wash_bean"),
            News::Stuck => {
                fx.sounds.play("pick_bad");
                advice = Some("Too slow, cherries slip through whole. More water!");
            }
            News::Broken => {
                fx.sounds.play("crack");
                fx.puff(Puff::Bean, mouth, 0.0, 3);
                fx.shake.0 = fx.shake.0.max(0.25);
                advice = Some("Too fast, beans are breaking. Less water!");
            }
            News::BeanLost => {
                fx.sounds.play("sink");
                advice = Some("Beans are going over the board!");
            }
            News::SkinGone => {}
            News::Surge => {
                fx.sounds.play("splash");
                remarks.say("The river swells!");
                game.quiet = 2.0;
            }
            News::Leaves => {
                fx.sounds.play("rustle");
                remarks.say("Leaves clog the gate. Pull it wide open for a moment!");
                game.quiet = 3.0;
            }
            News::LeavesGone => {
                fx.sounds.play("splash");
                remarks.say("The leaves are through. Careful now!");
                game.quiet = 2.0;
            }
            News::Clump => {
                fx.sounds.play("dull");
                remarks.say("A clump of cherries jams the drum. It needs a push.");
                game.quiet = 3.0;
            }
            News::ClumpGone => fx.sounds.play("pop"),
            News::HopperEmpty => {
                remarks.say("The hopper is empty. Skim off the last skins!");
                game.quiet = 3.0;
            }
        }
    }
    game.quiet -= dt;
    if advice.is_none() && mill.count(Kind::Skin) > 12 {
        advice = Some("Skins are piling up. Lower the board for a moment.");
    }
    if let Some(advice) = advice.filter(|_| game.quiet < 0.0) {
        remarks.say(advice);
        game.quiet = 4.0;
    }
    game.spray += dt * pace * mill.gate * 9.0;
    while game.spray > 1.0 {
        game.spray -= 1.0;
        let side = fx.dice.0.range(-10.0, 34.0);
        fx.puff(Puff::Water, hands.over(WHEEL[0] + side, CHANNEL_BED - 16.0), 0.0, 1);
    }

    #[cfg(feature = "dev")]
    fx.commands.insert_resource(crate::demo::Eyes(mill.speed - PACE, mill.leaves > 0.0, mill.count(Kind::Skin)));

    if mill.is_done() {
        let care = play.wash(game.variety, mill.care());
        fx.puff(Puff::Spark, hands.over(380.0, 210.0), 10.0, 24);
        let [stuck, broken, away, skins] = mill.losses().map(|share| (share * 100.0).round() as u32);
        let lost: Vec<String> = [
            (stuck, "never left their fruit, the wheel was too slow"),
            (broken, "broke, the wheel was too fast"),
            (away, "went over the tail board"),
            (skins, "of the skins stayed among the beans"),
        ]
        .into_iter()
        .filter(|(share, _)| *share > 1)
        .map(|(share, how)| format!("{share}% {how}."))
        .collect();
        let lost = if lost.is_empty() { "Not a bean lost.".to_string() } else { lost.join(" ") };
        let title = if care > 0.9 { "Clean beans" } else if care > 0.5 { "Mostly clean beans" } else { "Well, they are wet" };
        outcome(&mut fx.commands, &ui, Mode::Wash, None, title, care, &format!("{lost} Now spread them on a drying bed at the sun patio."));
    }
}

fn show(time: Res<Time>, hands: Hands, mut game: ResMut<Washing>, over: Option<Single<&Outcome>>, stream: Res<Stream>, mut images: ResMut<Assets<Image>>, mut parts: Query<(&Part, &mut Sprite, &mut Transform)>) {
    if over.is_some() {
        // The river goes on while the result is read.
        game.mill.advance(time.delta_secs(), 0.0, hands.held());
    }
    let mill = &game.mill;
    if let Some(pixels) = images.get_mut(&stream.0).as_mut().and_then(|image| image.data.as_mut()) {
        mill.paint(pixels);
    }
    let turns = mill.angle / std::f32::consts::TAU;
    let frame = |rounds: f32, count: usize| ((rounds.rem_euclid(1.0) * count as f32) as usize).min(count - 1);
    let rattle = if mill.speed > PACE + BAND || mill.clump > 0.0 { (time.elapsed_secs() * 60.0).sin().round() } else { 0.0 };
    for (part, mut sprite, mut place) in &mut parts {
        let index = match part {
            Part::Wheel => frame(turns * 8.0, 16),
            Part::Drum => {
                place.translation = at(DRUM[0] + 0.5 + rattle, DRUM[1] + 0.5, place.translation.z).translation;
                frame(turns * 14.0, 6)
            }
            Part::Belt => frame(turns * 5.0, 6),
            Part::Gate => {
                place.translation = at(GATE + 0.5, mill.sill().round(), place.translation.z).translation;
                0
            }
            Part::Board => {
                let top = mill.crest().round() - 2.0;
                place.translation = at(TAIL - 3.0, top, place.translation.z).translation;
                sprite.rect = Some(Rect::new(0.0, 0.0, 13.0, CHANNEL_BED + 1.0 - top));
                0
            }
        };
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = index;
        }
    }
}
