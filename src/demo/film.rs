//! Scenes for the trailer: `COFFEE_PART=film_<scene>` plays one in steps of exactly 1/60 s, however long a frame takes,
//! and writes every take without loss, with a list of what could be heard. `trailer/cut.py` puts the takes together.

use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufWriter, Write},
    process::{Child, Command, Stdio},
    sync::mpsc::{SyncSender, sync_channel},
    thread::JoinHandle,
    time::Duration,
};

use bevy::{camera::visibility::VisibilitySystems, render::view::screenshot::ScreenshotCaptured, time::TimeUpdateStrategy};

use super::*;
use crate::{
    player::Focus,
    prompt::Prompt,
    sound::{Heard, Loops, Mood as Tone},
};

const RATE: f32 = 60.0;

struct Take {
    name: &'static str,
    frame: u32,
    pictures: SyncSender<(u32, Image)>,
    sounds: BufWriter<File>,
}

/// The take that is running, and the ones that are still being written.
#[derive(Resource, Default)]
struct Reel {
    take: Option<Take>,
    writers: Vec<JoinHandle<u32>>,
}

/// Nothing to read and nothing to press in the picture.
#[derive(Resource, Default)]
struct Clean(bool);

/// Moves the camera in a straight line, whatever the player does.
#[derive(Resource)]
struct Crane {
    from: (Vec2, f32),
    to: (Vec2, f32),
    seconds: f32,
    time: f32,
    eased: bool,
}

/// Follows the player from closer up than the game does.
#[derive(Resource)]
struct Close(f32);

pub fn plugin(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / RATE)))
        .insert_resource(Settings { text_speed: 3, arrow: false, ..default() })
        .init_resource::<Reel>()
        .init_resource::<Clean>()
        .init_resource::<Heard>()
        .add_systems(PreUpdate, (ride, chase_player.run_if(resource_exists::<Close>)).chain().after(run))
        .add_systems(SpawnScene, listen)
        .add_systems(PostUpdate, tidy.after(TransformSystems::Propagate).before(VisibilitySystems::VisibilityPropagate))
        .add_systems(Last, expose);
}

fn tidy(clean: Res<Clean>, mut parts: Query<&mut Visibility, Or<((With<Node>, Without<ChildOf>), With<Prompt>, (With<Text2d>, Without<ChildOf>))>>) {
    if clean.0 {
        parts.iter_mut().for_each(|mut v| _ = v.set_if_neq(Visibility::Hidden));
    }
}

fn ride(time: Res<Time<Real>>, crane: Option<ResMut<Crane>>, mut focus: ResMut<Focus>) {
    let Some(mut crane) = crane else { return };
    crane.time += time.delta_secs();
    let t = (crane.time / crane.seconds).min(1.0);
    let t = if crane.eased { t * t * (3.0 - 2.0 * t) } else { t };
    let zoom = (crane.from.1.ln() * (1.0 - t) + crane.to.1.ln() * t).exp();
    focus.jump((crane.from.0.lerp(crane.to.0, t), zoom));
}

fn chase_player(close: Res<Close>, player: Single<&Player>, mut focus: ResMut<Focus>) {
    let to = (player.at + player.velocity * 0.16 - Vec2::Y * 12.0, close.0);
    if close.is_added() { focus.jump(to) } else { focus.on = Some(to) }
}

fn listen(mut reel: ResMut<Reel>, mut heard: ResMut<Heard>, loops: Res<Loops>, tone: Res<Tone>) {
    let strikes = std::mem::take(&mut heard.0);
    let Some(take) = &mut reel.take else { return };
    for (name, volume, pitch) in strikes {
        writeln!(take.sounds, "{}\tonce\t{name}\t{volume}\t{pitch}", take.frame).expect("the sound list can be written");
    }
    for (kind, wanted) in [("loop", loops.wanted()), ("air", &tone.ambience[..])] {
        for (name, volume) in wanted {
            writeln!(take.sounds, "{}\t{kind}\t{name}\t{volume}\t1", take.frame).expect("the sound list can be written");
        }
    }
}

fn expose(mut commands: Commands, mut reel: ResMut<Reel>) {
    let Some(take) = &mut reel.take else { return };
    let (frame, pictures) = (take.frame, take.pictures.clone());
    take.frame += 1;
    commands.spawn(Screenshot::primary_window()).observe(move |shot: On<ScreenshotCaptured>| pictures.send((frame, shot.image.clone())).expect("the writer listens"));
}

fn encoder(file: &str, size: UVec2) -> Child {
    let size = format!("{}x{}", size.x, size.y);
    Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", &size, "-r", "60", "-i", "-", "-c:v", "libx264rgb", "-preset", "ultrafast", "-qp", "0", file])
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg is installed")
}

/// Starts a take.
fn roll(name: &'static str) -> Step {
    act(move |world| {
        let folder = std::env::var("COFFEE_DEMO").unwrap_or_default();
        let (pictures, films) = sync_channel::<(u32, Image)>(16);
        let file = format!("{folder}/{name}.mkv");
        let writer = std::thread::spawn(move || {
            let (mut early, mut next, mut encoder_) = (BTreeMap::new(), 0, None);
            for (frame, image) in films {
                early.insert(frame, image);
                while let Some(image) = early.remove(&next) {
                    let encoder = encoder_.get_or_insert_with(|| encoder(&file, image.size()));
                    let picture = image.try_into_dynamic().expect("the screen has a plain format").to_rgb8();
                    encoder.stdin.as_mut().expect("ffmpeg listens").write_all(&picture).expect("ffmpeg takes the picture");
                    next += 1;
                }
            }
            if let Some(mut encoder) = encoder_ {
                drop(encoder.stdin.take());
                encoder.wait().expect("ffmpeg finishes");
            }
            next
        });
        let sounds = BufWriter::new(File::create(format!("{folder}/{name}.tsv")).expect("the folder exists"));
        let mut reel = world.resource_mut::<Reel>();
        reel.writers.push(writer);
        reel.take = Some(Take { name, frame: 0, pictures, sounds });
    })
}

fn cut() -> Step {
    act(|world| {
        if let Some(take) = world.resource_mut::<Reel>().take.take() {
            info!("demo take {}: {:.1} s", take.name, take.frame as f32 / RATE);
        }
    })
}

/// Waits for the last pictures.
fn wrap() -> Step {
    Box::new(|world, _| world.resource::<Reel>().writers.iter().all(JoinHandle::is_finished))
}

fn take_of(name: &'static str, steps: Vec<Step>) -> Vec<Step> {
    std::iter::once(roll(name)).chain(steps).chain([cut()]).collect()
}

fn clean(on: bool) -> Step {
    act(move |world| world.resource_mut::<Clean>().0 = on)
}

fn crane(from: (f32, f32, f32), to: (f32, f32, f32), seconds: f32, eased: bool) -> Step {
    let place = |(x, y, zoom): (f32, f32, f32)| (Vec2::new(x, y), zoom);
    act(move |world| world.insert_resource(Crane { from: place(from), to: place(to), seconds, time: 0.0, eased }))
}

fn close(zoom: f32) -> Step {
    act(move |world| {
        world.remove_resource::<Crane>();
        world.insert_resource(Close(zoom));
    })
}

/// The camera goes back to where the game has it.
fn as_usual() -> Step {
    act(|world| {
        world.remove_resource::<Close>();
        world.resource_mut::<Focus>().on = None;
    })
}

fn at(x: f32, y: f32) -> Step {
    act(move |world| put(world, Vec2::new(x, y)))
}

fn press(code: Control, down: bool) -> Step {
    act(move |world| key(world, code, down))
}

fn speed(times: f32) -> Step {
    act(move |world| world.resource_mut::<Time<Virtual>>().set_relative_speed(times))
}

/// A valley that somebody has lived in for a while.
fn lived_in(world: &mut World) {
    let mut play = world.resource_mut::<Play>();
    play.day = 9;
    play.coins = 640;
    play.upgrades.extend(Upgrade::ALL);
    play.plots = (0..15)
        .map(|i| coffee_sim::farm::Plot { bush: Some(coffee_sim::farm::Bush { variety: [Variety::Valley, Variety::Cloud, Variety::Ember][i / 5], growth: if (5..9).contains(&i) { 3 } else { 4 } }), watered: false, rich: 0 })
        .collect();
    play.beds.resize(3, Default::default());
}

pub fn scene(name: &str) -> Vec<Step> {
    let steps = match name {
        "pans" => pans(),
        "farm" => field(),
        "wash" => washing(),
        "dry" => drying(),
        "sand" => sand_coffee(),
        "drip" => drip(),
        "toss" => toss(),
        "brick" => brick(),
        "day" => whole_day(),
        "roast" => roasting(),
        "melt" => melting(),
        "bench" => espresso(),
        "cafe" => guests(),
        "wild" => woods(),
        "pack" => gathering(),
        "water" => swimming(),
        "fire" => camp(),
        "rain" => shower(),
        "forge" => smithy(),
        "pottery" => pottery(),
        "belts" => conveyor(),
        "skills" => stars(),
        "festival" => lanterns(),
        "rest" => idling(),
        "title" => ending(),
        _ => panic!("there is no scene called {name}"),
    };
    let mut all = start();
    all.extend([act(lived_in), clean(true)]);
    all.extend(steps);
    all.push(wrap());
    all
}

/// The valley without anybody in a hurry.
fn pans() -> Vec<Step> {
    let mut steps = vec![hour(7.2), at(1400.0, 1262.0), wait(0.5)];
    let shots: [(&'static str, f32, (f32, f32, f32), (f32, f32, f32), f32); 9] = [
        ("pan_mill", 7.2, (1560.0, 1130.0, 1.0), (1830.0, 1130.0, 1.0), 9.0),
        ("pan_orchard", 7.4, (860.0, 1660.0, 1.0), (1100.0, 1660.0, 1.0), 8.0),
        ("pan_forest", 8.5, (420.0, 200.0, 1.0), (660.0, 200.0, 1.0), 8.0),
        ("pan_moor", 10.0, (300.0, 2120.0, 1.0), (300.0, 2360.0, 1.0), 8.0),
        ("pan_quarry", 21.3, (2060.0, 2200.0, 1.0), (2300.0, 2200.0, 1.0), 8.0),
        ("pan_market", 18.6, (2050.0, 800.0, 1.0), (2290.0, 800.0, 1.0), 8.0),
        ("pan_wide", 7.4, (900.0, 900.0, 2.0), (1380.0, 900.0, 2.0), 8.0),
        ("pan_wide_dusk", 18.5, (1380.0, 900.0, 2.0), (1860.0, 900.0, 2.0), 8.0),
        ("pan_timber", 9.0, (1100.0, 2250.0, 1.0), (1340.0, 2250.0, 1.0), 8.0),
    ];
    for (i, (name, time, from, to, seconds)) in shots.into_iter().enumerate() {
        steps.extend([hour(time), crane(from, to, seconds, false), wait(0.4), crane(from, to, seconds, false)]);
        let more = if i == 0 { vec![walk(SpotKind::Wash, 0), wait(3.5)] } else { vec![wait(seconds)] };
        steps.extend(take_of(name, more));
    }
    steps
}

fn field() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![hour(7.6), jump(SpotKind::Plot, 5), wait(1.2)];
    steps.extend(take_of("water_bushes", vec![wait(0.3), walk(SpotKind::Plot, 6), hold(Use, 0.5), wait(0.25), walk(SpotKind::Plot, 7), hold(Use, 0.5), wait(0.25), walk(SpotKind::Plot, 8), hold(Use, 0.5), wait(1.0)]));
    steps.extend([act(|w| w.resource_mut::<Play>().plots[1].bush.as_mut().expect("a bush grows here").growth = 4), jump(SpotKind::Plot, 1), wait(0.4), tap(Use), until(Mode::Pick), wait(0.3)]);
    steps.extend(take_of("pick", vec![pick_until(16.0)]));
    steps
}

fn washing() -> Vec<Step> {
    let mut steps = vec![hour(9.0), act(|w| {
        let mut play = w.resource_mut::<Play>();
        play.pantry = Pantry::default();
        play.pantry.add(Beans { variety: Variety::Valley, form: Form::Cherry, quality: 0.9, amount: 14 });
    }), jump(SpotKind::Wash, 0), wait(0.5), tap(Control::Use), until(Mode::Wash), wait(0.6), roll("wash")];
    steps.extend([mill(20.0), cut()]);
    steps
}

fn drying() -> Vec<Step> {
    let mut steps = vec![hour(9.0), act(|w| {
        let mut play = w.resource_mut::<Play>();
        play.pantry = Pantry::default();
        play.pantry.add(Beans { variety: Variety::Valley, form: Form::Washed, quality: 0.9, amount: 40 });
    }), jump(SpotKind::Bed, 0), wait(0.8), tap(Control::Use), wait(1.2), jump(SpotKind::Bed, 1), wait(0.6), tap(Control::Use), wait(1.2), jump(SpotKind::Bed, 2), wait(0.6), tap(Control::Use), wait(1.2), act(|w| w.resource_mut::<Play>().pass(1.8)), close(2.0 / 3.0), at(1180.0, 1346.0), wait(4.0)];
    steps.extend(take_of("rake", vec![walk(SpotKind::Bed, 0), tap(Control::Use), wait(1.1), walk(SpotKind::Bed, 1), tap(Control::Use), wait(1.4)]));
    steps
}

fn roasting() -> Vec<Step> {
    use Control::*;
    vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.pantry = Pantry::default();
            play.pantry.add(Beans { variety: Variety::Valley, form: Form::Green, quality: 0.9, amount: 14 });
            play.add_materials(Material::Wood, 12);
            play.fit(Part::Drum, Gear { metal: Metal::Copper, quality: 0.9 });
        }),
        jump(SpotKind::Roast, 0), wait(0.5), tap(Use), until(Mode::Roast), wait(0.8), roll("roast"), tap(Up), wait(0.4), tap(Up), wait(0.4), roaster(5.0), tap(Up), roaster(9.0), tap(Up), roaster(LIMIT_SECONDS - 1.0), tap(Use), wait(6.0), cut(),
    ]
}

fn melting() -> Vec<Step> {
    use Control::*;
    vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            play.pantry = Pantry::default();
            play.pantry.add(Beans { variety: Variety::Valley, form: Form::Green, quality: 0.9, amount: 12 });
            play.add_materials(Material::Moonwood, 6);
        }),
        jump(SpotKind::Roast, 0), wait(0.5), tap(Use), until(Mode::Roast), wait(0.8), tap(Up), wait(0.4), tap(Up), wait(0.4), tap(Up), wait(0.3), roll("melt"), press(Space, true),
        Box::new(|w, t| t > 21.0 || w.resource::<Play>().leaky), press(Space, false), wait(3.0), cut(),
    ]
}

fn espresso() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![act(stock), hour(18.2)];
    let mut also = |more: Vec<Step>| steps.extend(more);
    also(to_bench());
    also(take_of("bench_look", vec![wait(3.0)]));
    also(vec![roll("grind")]);
    also(grind(2, 2.5));
    also(vec![cut()]);
    also(take());
    also(with(Tool::Machine));
    also(vec![until(Mode::Lever), wait(0.3), roll("lever"), wait(0.3), pull(37.0), wait(0.4), cut()]);
    also(take());
    also(with(Tool::Cup));
    also(with(Tool::Jug));
    also(vec![until(Mode::Steam), roll("steam"), steam(0.27), press(Space, false), press(Up, false), press(Down, false), wait(0.3), cut()]);
    also(take());
    also(with(Tool::Cup));
    also(vec![until(Mode::Pour), wait(0.2), act(|w| w.resource_mut::<PouringHand>().pouring = false), tap(Swap), wait(0.1), tap(Swap), wait(0.1), tap(Swap), wait(0.1), tap(Swap), wait(0.1), tap(Swap), wait(0.1), tap(Swap), wait(0.2), roll("pour"), pour(Pattern::Leaf), wait(1.2), cut(), tap(Use), wait(0.6), tap(Use), until(Mode::Bench), wait(0.3)]);
    also(with(Tool::Cup));
    also(vec![wait(0.8), tap(Use), until(Mode::World)]);
    steps
}

fn brew_with(notch: usize, spoons: f32, tool: Tool) -> Vec<Step> {
    let mut steps = vec![act(stock)];
    steps.extend(to_bench());
    steps.extend(grind(notch, spoons));
    steps.extend(take());
    steps.extend(with(tool));
    steps
}

fn sand_coffee() -> Vec<Step> {
    let mut steps = brew_with(0, 1.0, Tool::Pot);
    steps.extend([until(Mode::Sand), hold(Control::Up, 1.55), wait(0.2), roll("sand"), sand(3), press(Control::Space, false), wait(0.5), cut()]);
    steps
}

fn drip() -> Vec<Step> {
    let mut steps = brew_with(7, 4.0, Tool::Filter);
    steps.extend([until(Mode::Drip), roll("drip"), hold(Control::Space, 4.6), wait(1.0), cut()]);
    steps
}

fn toss() -> Vec<Step> {
    use Control::*;
    let mut steps = brew_with(7, 4.0, Tool::Filter);
    steps.extend([until(Mode::Drip), hold(Space, 4.6), wait(1.0)]);
    steps.extend(take());
    steps.extend(with(Tool::Cup));
    steps.extend(add(Extra::SweetMilk, Tool::Cup, 1));
    steps.extend(with(Tool::Tins));
    steps.extend([until(Mode::Toss), wait(0.3), hold(Space, 4.0), wait(0.8), roll("toss"), hold(Space, 4.0), wait(0.8), hold(Space, 4.0), wait(0.8), cut()]);
    steps
}

fn guests() -> Vec<Step> {
    let cup = |w: &mut World, drink| w.resource_mut::<Play>().cup = Some(Coffee { drink, variety: Variety::Cloud, roast: RoastLevel::Light, beans: 0.9, shot: 0.9, art: coffee_sim::latte::Star::Gold, heat: Coffee::fresh() });
    let mut steps = vec![
        hour(9.0), act(|w| w.resource_mut::<Play>().open = true), jump(SpotKind::Brew, 0), speed(8.0), wait(9.0), speed(1.0), wait(4.0), crane((1350.0, 760.0, 2.0 / 3.0), (1350.0, 775.0, 2.0 / 3.0), 5.0, false),
    ];
    steps.extend([roll("queue"), wait(4.0), cut(), close(2.0 / 3.0)]);
    for (name, drink) in [("serve_1", Drink::Latte), ("serve_2", Drink::Latte)] {
        steps.extend([
            act(|w| w.resource_mut::<Play>().cup = None),
            meet(|p| p == Phase::Ordering, Vec2::new(0.0, -62.0)), wait(0.5), tap(Control::Use), until(Mode::Talk), wait(0.3), tap(Control::Use), until(Mode::World),
            act(move |w| cup(w, drink)), wait(3.0),
            meet(|p| p == Phase::Waiting, Vec2::new(46.0, 30.0)), wait(0.5), roll(name),
            Box::new(|world, t| {
                let mut guests = world.query::<&Guest>();
                let Some(to) = guests.iter(world).find(|g| g.phase == Phase::Waiting).map(|g| g.at + Vec2::new(0.0, 16.0)) else { return true };
                let gap = to - player(world, |p| p.at);
                for (code, down) in [(Control::Right, gap.x > 2.5), (Control::Left, gap.x < -2.5), (Control::Down, gap.y > 2.5), (Control::Up, gap.y < -2.5)] {
                    key(world, code, down);
                }
                gap.length() < 5.0 || t > 4.0
            }),
            act(|w| [Control::Up, Control::Down, Control::Left, Control::Right].into_iter().for_each(|k| key(w, k, false))),
            wait(0.2), tap(Control::Use), wait(2.6), cut(),
        ]);
    }
    steps.extend([hour(18.7), jump(SpotKind::Cat, 0), wait(4.0), roll("cat"), tap(Control::Use), wait(3.0), cut()]);
    steps
}

fn woods() -> Vec<Step> {
    let falls = || Box::new(|w: &mut World, _: f32| !w.resource::<Tools>().is_busy()) as Step;
    let (tree, rock, sky) = (Job::Tree(2), Job::Rock(1), Job::Rock(17));
    vec![
        hour(9.0), close(2.0 / 3.0), beside(tree, Side::Front), wait(4.0), roll("fell"), swing(tree, None, 2), beside(tree, Side::Left), wait(0.12), swing(tree, None, 12), falls(), wait(1.2), cut(),
        beside(rock, Side::Front), wait(4.0), roll("mine"), swing(rock, None, 2), beside(rock, Side::Right), wait(0.12), swing(rock, None, 12), falls(), wait(1.2), cut(),
        fit(Part::Pick, Metal::Iron), beside(sky, Side::Front), wait(4.0), roll("mine_sky"), chase(sky), falls(), wait(1.2), cut(),
    ]
}

fn gathering() -> Vec<Step> {
    use Control::*;
    vec![
        hour(9.5), fit(Part::Frame, Metal::Iron), at(1220.0, 2310.0), wait(4.0), roll("gather"), press(Use, true), press(Right, true),
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            let things = [Material::Wood, Material::Stone, Material::Wood, Material::Copper, Material::Clay, Material::Wood, Material::Crystal, Material::Stone, Material::Ironbark, Material::Copper, Material::Wood, Material::Stone];
            for (i, what) in things.into_iter().enumerate() {
                play.drop_at(what, (1262.0 + 15.0 * i as f32, 2310.0 + [6.0, -9.0, 1.0, 10.0][i % 4]));
            }
        }),
        wait(2.9), press(Right, false), wait(0.9), press(Use, false), wait(0.4), tap(Remove), wait(0.5), tap(Remove), wait(1.4), cut(),
    ]
}

fn swimming() -> Vec<Step> {
    use Control::*;
    let upstream = |gap: f32| act(move |world: &mut World| {
        let map = world.resource::<Valley>();
        let middle = |i: usize| Vec2::from(map.river.place(i as f32 / 2000.0, 0.0));
        let below = (100..2000).find(|&i| map.grid.is_below_bridge(middle(i).into())).expect("there is a bridge");
        let at = middle(below) - Vec2::from(map.river.flow(middle(below).into())).normalize_or_zero() * gap;
        put(world, at);
        world.query::<&mut Player>().single_mut(world).expect("there is a player").in_water = true;
    });
    let bank = act(|world| {
        let map = world.resource::<Valley>();
        let start = map.spot(SpotKind::Wash, 0).at();
        let at = (0..400).map(|i| start + Vec2::new(i as f32, 150.0)).find(|p| map.grid.is_water((*p + Vec2::X * 14.0).into(), 7.0)).expect("there is a river");
        put(world, at - Vec2::X * 40.0);
    });
    vec![
        hour(10.0), close(2.0 / 3.0), bank, wait(4.0), roll("wade"), press(Right, true), wait(1.7), press(Right, false), wait(1.2), press(Down, true), tap(Space), wait(1.2), press(Down, false), wait(0.5), tap(Use), wait(2.6), cut(),
        upstream(95.0), wait(1.0), roll("bridge"), press(Down, true), wait(1.0), tap(Space), wait(3.6), press(Down, false), wait(1.0), cut(),
    ]
}

fn near_fire(world: &World, dx: f32, dy: f32) -> (f32, f32) {
    let fire = &world.resource::<Play>().fires[0];
    (fire.x + dx, fire.y + dy)
}

fn camp() -> Vec<Step> {
    use Control::*;
    let drop = |things: &'static [(Material, f32, f32)]| act(move |w| {
        for &(m, dx, dy) in things {
            let place = near_fire(w, dx, dy);
            w.resource_mut::<Play>().drop_at(m, place);
        }
    });
    vec![
        hour(20.6), close(2.0 / 3.0), face(Thing::Campfire, 0, 46.0), wait(4.0), as_usual(), wait(1.0), carry(&[Material::Wood, Material::Wood, Material::Wood]), hold(Left, 0.06), wait(1.4), roll("throw_wood"), wait(0.3), tap(Remove), wait(1.1), tap(Remove), wait(1.6), cut(),
        act(|w| {
            w.resource_mut::<Play>().loose.clear();
            let (x, y) = near_fire(w, 0.0, 0.0);
            w.remove_resource::<Close>();
            let view = (Vec2::new(x + 26.0, y - 14.0), 0.5);
            w.insert_resource(Crane { from: view, to: view, seconds: 1.0, time: 0.0, eased: false });
            put(w, Vec2::new(x + 88.0, y - 4.0));
        }),
        drop(&[(Material::Wood, 16.0, -2.0), (Material::Wood, 23.0, -6.0), (Material::Wood, 30.0, -10.0), (Material::Wood, 37.0, -14.0), (Material::Wood, 44.0, -18.0), (Material::Wood, 51.0, -22.0), (Material::Wood, 58.0, -26.0)]),
        tap(Left), speed(3.0), wait(1.0), roll("spread"), wait(14.0), cut(), speed(1.0),
    ]
}

fn brick() -> Vec<Step> {
    vec![
        hour(20.6), close(0.5), face(Thing::Campfire, 0, 40.0), wait(4.0),
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            let (x, y) = (play.fires[0].x, play.fires[0].y);
            for (dx, dy) in [(-15.0, 6.0), (16.0, 5.0), (0.0, 13.0)] {
                play.drop_at(Material::Clay, (x + dx, y + dy));
            }
            play.loose.iter_mut().for_each(|l| (l.heat, l.done) = (400.0, 0.8 - 0.05 * l.x.fract()));
        }),
        roll("brick"), Box::new(|w, t| lies(w.resource::<Play>(), Material::Brick) > 2 || t > 20.0), wait(2.0), cut(),
    ]
}

fn shower() -> Vec<Step> {
    vec![
        act(|w| {
            let mut play = w.resource_mut::<Play>();
            let hours = |day| (0..80).map(move |i| 8.0 + i as f32 * 0.1).find(move |&h| coffee_sim::weather::sky(day, h).rain > 0.75);
            let (day, hour) = (3..200).find_map(|day| Some((day, hours(day)?))).expect("it rains on some day");
            (play.day, play.hour) = (day, hour);
            play.cup = Some(Coffee { drink: Drink::Latte, variety: Variety::Valley, roast: RoastLevel::Medium, beans: 0.8, shot: 0.8, art: coffee_sim::latte::Star::Gold, heat: Coffee::fresh() });
        }),
        close(2.0 / 3.0), at(1560.0, 1262.0), wait(4.0), roll("rain_walk"), walk(SpotKind::Wash, 0), wait(3.0), cut(),
    ]
}

fn smithy() -> Vec<Step> {
    use Control::*;
    let mut steps = vec![hour(17.0), act(|w| {
        let mut play = w.resource_mut::<Play>();
        [(Material::Ironbark, 9), (Material::Iron, 9)].into_iter().for_each(|(m, n)| play.add_materials(m, n));
    })];
    steps.extend(plan(Part::Axe, Metal::Iron));
    steps.extend([tap(Use), until(Mode::Forge), wait(0.3), roll("forge"), smith(60), press(Up, false), press(Space, false), wait(0.3), tap(Use), wait(2.0), cut()]);
    steps
}

fn pottery() -> Vec<Step> {
    use Control::*;
    vec![
        hour(16.0), act(|w| {
            let mut play = w.resource_mut::<Play>();
            Material::ALL.into_iter().for_each(|m| play.add_materials(m, 6));
        }),
        jump(SpotKind::Wheel, 0), wait(0.8), tap(Use), until(Mode::Potter), wait(0.3), tap(Down), tap(Down), tap(Right), wait(0.3), tap(Down), tap(Use), until(Mode::Throw), wait(0.2),
        roll("throw"), throw(), cut(), press(Left, false), press(Right, false), wait(0.5), tap(Use), until(Mode::World),
    ]
}

fn conveyor() -> Vec<Step> {
    use Control::*;
    let beans = |form| Beans { variety: Variety::Valley, form, quality: 0.8, amount: 60 };
    vec![
        act(move |w| {
            let mut play = w.resource_mut::<Play>();
            play.pantry.add(beans(Form::Cherry));
            play.pantry.add(beans(Form::Washed));
            [Material::Wood, Material::Copper].into_iter().for_each(|m| play.add_materials(m, 60));
        }),
        hour(9.0), jump(SpotKind::Wash, 0), wait(1.0), roll("belt_roll"), tap(Turn), wait(0.1), walk(SpotKind::Bed, 2), wait(0.1), tap(Use), wait(1.0), cut(),
        jump(SpotKind::Well, 0), wait(0.5), tap(Turn), wait(0.1), press(Sprint, true), walk(SpotKind::Wash, 0), press(Sprint, false), tap(Use), wait(9.0),
        crane((1500.0, 1250.0, 1.0), (1740.0, 1190.0, 1.0), 8.0, false), at(1700.0, 1100.0), wait(0.6), roll("belt_run"), wait(8.0), cut(),
    ]
}

/// From one bud to the whole tree.
fn stars() -> Vec<Step> {
    use Control::*;
    let grow = |share: usize| act(move |w: &mut World| {
        let mut play = w.resource_mut::<Play>();
        let nodes = Which::Great.tree().nodes.len();
        (0..nodes).cycle().take(nodes * 12).enumerate().filter(|(i, _)| i % 3 < share).for_each(|(_, i)| _ = play.skills.take(Which::Great, i));
    });
    vec![
        hour(22.0), jump(SpotKind::Stones, 0), wait(0.3), act(|w| {
            let mut play = w.resource_mut::<Play>();
            Skill::ALL.into_iter().for_each(|s| _ = play.practise(s, 4000.0, 4000.0, 1.0));
            play.skills.live(400_000.0);
            for which in Which::all().skip(1) {
                (0..which.tree().nodes.len()).cycle().take(40).for_each(|i| _ = play.skills.take(which, i));
            }
        }),
        wait(0.5), tap(Use), until(Mode::Skills), wait(0.8), roll("skill_take"), tap(Use), wait(0.7), tap(Up), wait(0.2), tap(Use), wait(0.7), tap(Up), wait(0.2), tap(Use), wait(1.0), cut(),
        tap(Back), until(Mode::World), grow(3), wait(0.3), tap(Use), until(Mode::Skills), wait(0.8), roll("skill_zoom"), wait(0.6), tap(Swap), wait(1.2), tap(Swap), wait(3.0), cut(),
        roll("skill_small"), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), tap(Turn), wait(1.2), cut(),
    ]
}

fn lanterns() -> Vec<Step> {
    let mut steps = vec![act(|w| w.resource_mut::<Play>().granted.extend(Wish::ALL)), hour(20.5), jump(SpotKind::Stones, 0), wait(1.0), tap(Control::Use), until(Mode::Story), crane((1190.0, 160.0, 1.0), (1190.0, 160.0, 1.0), 1.0, false)];
    steps.extend((0..3).flat_map(|_| [wait(2.4), tap(Control::Use)]));
    steps.extend([wait(1.0), crane((1190.0, 160.0, 1.0), (1190.0, 145.0, 1.0), 14.0, false), roll("lanterns"), wait(14.0), cut()]);
    steps
}

fn idling() -> Vec<Step> {
    use Control::*;
    let up = || act(|w| w.query::<&mut Player>().single_mut(w).expect("there is a player").stand_up());
    vec![
        hour(9.5), close(2.0 / 3.0), face(Thing::Swing, 0, 0.0), wait(4.0), roll("swing"), tap(Use), wait(6.0), cut(), up(), wait(0.4),
        hour(16.8), face(Thing::Hammock, 0, 0.0), wait(4.0), roll("hammock"), tap(Use), wait(5.0), cut(), up(), wait(0.4),
        hour(21.6), jump(SpotKind::Spring, 0), wait(4.0), roll("spring"), tap(Use), wait(6.0), cut(), tap(Use), wait(0.8),
        hour(8.0), at(240.0, 700.0), wait(1.0), roll("sprint"), press(Sprint, true), press(Right, true), wait(1.0), tap(Space), wait(1.4), press(Right, false), press(Sprint, false), cut(),
    ]
}

/// Morning to night at the counter in a few seconds.
fn whole_day() -> Vec<Step> {
    vec![
        act(|w| w.resource_mut::<Play>().open = true), hour(7.0), at(1306.0, 748.0), crane((1350.0, 830.0, 1.0), (1350.0, 830.0, 1.0), 1.0, false), speed(6.0), wait(6.0),
        roll("day"),
        Box::new(|w, t| {
            w.resource_mut::<Play>().hour = 6.6 + 14.6 * (t / 7.0).min(1.0);
            t > 7.0
        }),
        cut(),
    ]
}

/// The cafe at night, and then the whole middle of the valley.
fn ending() -> Vec<Step> {
    vec![
        hour(21.0), at(1330.0, 818.0), crane((1350.0, 760.0, 2.0 / 3.0), (1350.0, 760.0, 2.0 / 3.0), 1.0, false), wait(4.0),
        roll("pull_back"), wait(0.6), crane((1350.0, 760.0, 2.0 / 3.0), (1350.0, 860.0, 2.0), 7.0, true), wait(20.0), cut(),
    ]
}
