//! The forge: choose a part and a metal, then hammer the glowing bar along the chalk line.

use bevy::{prelude::*, sprite::Anchor};
use coffee_sim::{
    forge::{Blow, Forge, SIZE, TALL},
    gear::{FUEL_PER_FIRE, Metal, Part, effect, fire},
    material::Material,
};

use super::{
    Outcome, open_overlay, outcome,
    scene::{Hands, Remarks, at, canvas, draw, footer, stage},
};
use crate::{
    Eye, Mode, Play,
    controls::{Control, Controls},
    fx::{Fx, Puff},
    list::List,
    sound::{Loops, Sounds},
    ui::{CREAM, GOLD, SOFT, Ui, spacer},
};

const VISIBLE: usize = 7;
/// Where the left end of the bar lies on the anvil, and where in the fire.
const ANVIL: Vec2 = Vec2::new(112.0, 192.0);
const HEARTH: Vec2 = Vec2::new(112.0, 118.0);
/// How fast the hammer moves along the bar with the keys.
const REACH: f32 = 0.55;

/// What lies on the anvil.
#[derive(Resource)]
pub struct Smithing {
    pub forge: Forge,
    /// The day on which the fire was lit.
    pub day: u32,
    fuel: Material,
    /// How far the bar is on its way from the anvil into the fire, from 0 to 1.
    carried: f32,
    /// The button was let go since the scene opened.
    ready: bool,
    quiet: f32,
    praised: bool,
    /// How far the hammer still is from the bar after a blow.
    rebound: f32,
}

#[derive(Resource)]
struct Bar(Handle<Image>);
#[derive(Component)]
struct Plans;
#[derive(Component)]
struct Hot;
#[derive(Component)]
struct Hammer;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, |mut commands: Commands, mut images: ResMut<Assets<Image>>| commands.insert_resource(Bar(canvas(&mut images, SIZE[0], SIZE[1]))))
        .add_systems(OnEnter(Mode::Smithy), open)
        .add_systems(Update, (choose, list_parts).chain().run_if(in_state(Mode::Smithy)))
        .add_systems(OnEnter(Mode::Forge), enter)
        .add_systems(Update, (hammer.run_if(not(any_with_component::<Outcome>)), show).chain().run_if(in_state(Mode::Forge)));
}

/// Metals that somebody has held in their hands, with every part they can become.
fn plans(play: &Play) -> Vec<(Part, Metal)> {
    let known = |metal: &Metal| *metal == Metal::Copper || play.knows(metal.ore().id());
    Metal::ALL.into_iter().filter(known).flat_map(|metal| Part::ALL.map(|part| (part, metal))).collect()
}

fn open(mut commands: Commands, ui: Ui, play: Res<Play>, mut list: ResMut<List>) {
    *list = List::new(plans(&play).len());
    commands.spawn((DespawnOnExit(Mode::Smithy), Plans, ui.window(980.0, 700.0)));
}

fn choose(mut commands: Commands, controls: Res<Controls>, list: Res<List>, mut play: ResMut<Play>, mut next: ResMut<NextState<Mode>>, mut sounds: Sounds) {
    if controls.just_pressed(Control::Back) {
        sounds.play("ui_no");
        next.set(Mode::World);
    } else if let Some(row) = list.chosen() {
        let (part, metal) = plans(&play)[row];
        let Some((fuel, forge)) = play.fuel(part, metal).zip(play.light_forge(part, metal)) else {
            sounds.play("ui_no");
            return;
        };
        sounds.play("kiln_light");
        commands.insert_resource(Smithing { forge, day: play.day, fuel, carried: 1.0, ready: false, quiet: 0.0, praised: false, rebound: 0.0 });
        next.set(Mode::Forge);
    }
}

fn list_parts(mut commands: Commands, ui: Ui, list: Res<List>, play: Res<Play>, panel: Single<(Entity, Ref<Plans>)>) {
    if !list.is_changed() && !panel.1.is_added() {
        return;
    }
    let plans = plans(&play);
    commands.entity(panel.0).despawn_children().with_children(|panel| {
        panel.spawn(ui.text("At the forge", 38.0, CREAM));
        panel.spawn((ui.text("The better part stays in use, and the other one is melted down again. Every fire takes two pieces of wood or charcoal, no hotter than the metal needs.", 23.0, SOFT), Node { margin: px(8).bottom(), ..default() }));
        for i in list.window(VISIBLE) {
            let (part, metal) = plans[i];
            let fuel = play.fuel(part, metal);
            let color = if fuel.is_some() { CREAM } else { SOFT };
            ui.row(panel, i).with_children(|row| {
                row.spawn(ui.tagged("gear_icons", &format!("{}_{}", part.id(), metal.name().to_lowercase()), 2.0));
                row.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0), ..default() }).with_children(|column| {
                    column.spawn(ui.text(format!("{} {}", metal.name(), part.name()), 28.0, color));
                    let now = match play.gear(part) {
                        Some(gear) => format!("{}, {}", gear.metal.name().to_lowercase(), effect(part, Some(gear))),
                        None => effect(part, None),
                    };
                    column.spawn(ui.text(format!("{} Now: {now}.", part.about()), 21.0, SOFT));
                });
                for (material, amount) in part.cost(metal) {
                    let have = play.materials(material);
                    row.spawn(ui.icon(material.id(), 2.0));
                    row.spawn(ui.text(format!("{}/{amount}", have.min(99)), 25.0, if have >= amount { GOLD } else { SOFT }));
                }
                row.spawn(Node { width: px(76), align_items: AlignItems::Center, column_gap: px(6), ..default() }).with_children(|fire| {
                    if let Some(fuel) = fuel {
                        fire.spawn(ui.text(format!("+{FUEL_PER_FIRE}"), 25.0, GOLD));
                        fire.spawn(ui.icon(fuel.id(), 2.0));
                    }
                });
            });
        }
        panel.spawn(spacer());
        panel.spawn(ui.text("W/S: choose    E: light the fire    Esc: leave", 22.0, SOFT));
    });
}

fn enter(mut commands: Commands, ui: Ui, bar: Res<Bar>, work: Res<Smithing>, camera: Single<Entity, With<Eye>>) {
    let flames = match work.fuel {
        Material::Moonwood => "moonwood",
        Material::Ironbark => "ironbark",
        Material::Charcoal => "charcoal",
        _ => "wood",
    };
    open_overlay(&mut commands, *camera, Mode::Forge).with_children(|scene| {
        scene.spawn((ui.sheets.still("forge_scene", 0), Transform::from_xyz(0.0, 0.0, 0.5)));
        scene.spawn((ui.sheets.looping("forge_flames", flames), at(240.0, 126.0, 1.0)));
        scene.spawn((ui.sheets.still("forge_anvil", 0), Anchor::TOP_LEFT, at(70.0, 190.0, 3.0)));
        scene.spawn((Hot, Sprite::from_image(bar.0.clone()), Anchor::BOTTOM_LEFT, at(HEARTH.x, HEARTH.y, 0.8)));
        scene.spawn((Hammer, ui.sheets.still("forge_hammer", 0), Anchor::BOTTOM_CENTER, at(240.0, 120.0, 5.0)));
    });
    stage(&mut commands, Mode::Forge).with_children(|stage| footer(stage, &ui, "Hold W or right mouse: into the fire    A/D or mouse: where to strike    Hold and let go Space or left mouse: strike    E: quench it, done"));
}

fn hammer(
    time: Res<Time>,
    hands: Hands,
    ui: Ui,
    mut work: ResMut<Smithing>,
    mut play: ResMut<Play>,
    mut next: ResMut<NextState<Mode>>,
    mut loops: ResMut<Loops>,
    mut remarks: Remarks,
    mut fx: Fx,
) {
    let dt = time.delta_secs();
    let work = &mut *work;
    let metal = work.forge.metal;
    let name = metal.name().to_lowercase();
    work.quiet -= dt;
    work.rebound = (work.rebound - dt * 5.0).max(0.0);
    work.ready |= !hands.held();
    let to_fire = hands.second();
    work.carried = (work.carried + if to_fire { 5.0 } else { -5.0 } * dt).clamp(0.0, 1.0);
    let in_fire = work.carried > 0.8;
    let lift = work.ready && work.carried == 0.0 && hands.held();

    work.forge.at = (work.forge.at + hands.arrows().x * REACH * dt).clamp(0.0, 0.999);
    if hands.moved() && let Some(pointer) = hands.pointer() {
        work.forge.at = ((pointer.x - ANVIL.x) / SIZE[0] as f32).clamp(0.0, 0.999);
    }

    if hands.keys.any_just_pressed([Control::Use, Control::Enter]) || hands.keys.just_pressed(Control::Back) {
        if work.forge.blows == 0 {
            play.give_up(&work.forge);
            fx.sounds.play("place");
            next.set(Mode::World);
        } else if hands.keys.just_pressed(Control::Back) {
            remarks.say("It is half a bar and half a tool. E quenches it, whatever it is by now.");
        } else {
            finish(work, &mut play, &ui, &hands, &mut fx);
        }
        return;
    }

    let raised = work.forge.raised;
    let blow = work.forge.advance(dt, in_fire, lift);
    loops.want("roast_fire", if to_fire { 0.9 } else { 0.4 });
    let warmth = work.forge.warmth();
    let face = work.forge.at * SIZE[0] as f32 + ANVIL.x;
    if let Some(blow) = blow {
        work.rebound = 1.0;
        let top = ANVIL.y - thickness(&work.forge) * TALL;
        let place = hands.over(face, top + 4.0);
        let power = 0.35 + 0.65 * raised;
        match blow {
            Blow::Soft => {
                fx.sounds.play_at("anvil", power, 1.0);
                fx.puff(Puff::Ember, place, 6.0, 6 + (16.0 * raised) as usize);
            }
            Blow::Stiff => {
                fx.sounds.play_at("anvil", power, 1.25);
                fx.puff(Puff::Spark, place, 6.0, 5);
                remarks.say(&format!("The {name} hardly moves. It wants to glow brighter."));
            }
            Blow::Cold => {
                fx.sounds.play_at("anvil_cold", power, 1.0);
                remarks.say(if raised > 0.6 { "Cold as a bell, and now it has a crack." } else { "Cold as a bell. Nothing moves." });
            }
        }
        work.quiet = 2.5;
        fx.shake.0 = 0.35 * raised;
    }
    let advice = match () {
        _ if work.forge.is_burning() => Some(format!("Sparks fly. The {name} burns away!")),
        _ if in_fire && work.forge.fire < metal.glow().0 + 0.1 && work.forge.fire - warmth < 0.09 => {
            let fuel = work.fuel.name().to_lowercase();
            Some(format!("The {fuel} gives all it has. The {name} will not glow any brighter in this fire."))
        }
        _ if work.forge.likeness() > 0.93 && !work.praised => {
            work.praised = true;
            Some(format!("That looks like {}. E quenches it.", article(work.forge.part)))
        }
        _ => None,
    };
    if let Some(advice) = advice.filter(|_| work.quiet < 0.0) {
        remarks.say(&advice);
        work.quiet = 3.5;
    }
    if work.forge.is_burning() || in_fire && fx.dice.0.unit() < dt * 14.0 {
        let x = ANVIL.x + fx.dice.0.range(20.0, SIZE[0] as f32 - 20.0);
        let y = if in_fire { HEARTH.y } else { ANVIL.y };
        fx.puff(if work.forge.is_burning() { Puff::Spark } else { Puff::Ember }, hands.over(x, y), 4.0, 1);
    }
}

fn praise(quality: f32) -> &'static str {
    match quality {
        q if q > 0.9 => "A master smith would be proud.",
        q if q > 0.7 => "Fine work.",
        q if q > 0.45 => "A bit lumpy, but it does its job.",
        _ => "Mostly a lump of metal.",
    }
}

fn article(part: Part) -> String {
    match part {
        Part::Axe => "an axe".into(),
        Part::Burrs => "a pair of burrs".into(),
        _ => format!("a {}", part.name()),
    }
}

/// How thick the bar is under the hammer.
fn thickness(forge: &Forge) -> f32 {
    forge.thick[(forge.at * forge.thick.len() as f32) as usize]
}

fn finish(work: &Smithing, play: &mut Play, ui: &Ui, hands: &Hands, fx: &mut Fx) {
    let forge = &work.forge;
    let (gear, fitted) = play.fit(forge.part, forge.finish());
    fx.sounds.play("quench");
    for x in [180.0, 240.0, 300.0] {
        fx.puff(Puff::Steam, hands.over(x, ANVIL.y), 4.0, 9);
    }
    let mut why = vec![praise(gear.quality).to_string()];
    if forge.likeness() < 0.75 {
        why.push(if fire(work.fuel) < forge.metal.glow().0 + 0.1 { "The metal never got hot enough to follow the hammer.".into() } else { "The shape is still far from the chalk line.".into() });
    }
    match forge.cracks.len() {
        0 => {}
        1 => why.push("It has a crack from a blow on cold metal.".into()),
        n => why.push(format!("It has {n} cracks from blows on cold metal.")),
    }
    if forge.burned > 0.05 {
        why.push(format!("{:.0}% of it burned away.", forge.burned * 100.0));
    }
    why.push(if fitted { format!("In use from now on: {}.", effect(forge.part, Some(gear))) } else { "Your old one is better, so this one is melted down again.".into() });
    let title = format!("{} {}", forge.metal.name(), forge.part.name());
    outcome(&mut fx.commands, ui, Mode::Forge, None, &title, gear.quality, &why.join(" "));
}

type Moving<'w, 's, T, Other> = Single<'w, 's, &'static mut Transform, (With<T>, Without<Other>)>;

fn show(work: Res<Smithing>, bar: Res<Bar>, mut images: ResMut<Assets<Image>>, mut hot: Moving<Hot, Hammer>, mut tool: Moving<Hammer, Hot>) {
    draw(&mut images, &bar.0, |pixels| work.forge.paint(pixels));
    let way = work.carried * work.carried * (3.0 - 2.0 * work.carried);
    let place = ANVIL.lerp(HEARTH, way);
    hot.translation = at(place.x, place.y.round(), if work.carried > 0.6 { 0.8 } else { 4.0 }).translation;
    let above = 10.0 + 62.0 * work.forge.raised + 18.0 * (1.0 - work.rebound) * (work.forge.raised == 0.0) as u8 as f32;
    let height = if work.rebound > 0.6 { 0.0 } else { above };
    let x = ANVIL.x + work.forge.at * SIZE[0] as f32;
    tool.translation = at(x.round(), (ANVIL.y - thickness(&work.forge) * TALL - height - 40.0 * way).round(), 5.0).translation;
}
