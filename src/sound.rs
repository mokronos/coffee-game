//! Everything heard. `audio/make.py` makes the files; this decides which of them play, and how loud.

use bevy::{
    audio::{PlaybackMode, Volume},
    ecs::system::SystemParam,
    platform::collections::HashMap,
    prelude::*,
};
use coffee_sim::rng::Rng;

use crate::together::echo::{Echo, Echoes};

/// Every file in `assets/sounds`, and how loud it sits among the others. The files themselves are all about equally loud.
const SOUNDS: &[(&str, f32)] = &[
    ("step_grass", 0.34), ("step_stone", 0.62), ("step_wood", 0.43), ("step_dirt", 0.59), ("dash", 0.4), ("water_pour", 0.58),
    ("plant", 0.67), ("dig", 0.62), ("pickup", 0.47), ("pop", 1.12), ("pick_bad", 0.89), ("wash_bean", 0.38), ("crack", 1.44),
    ("tamp", 0.77), ("rake", 0.5), ("spread", 0.58), ("success", 0.49), ("dull", 0.4), ("coin", 0.51), ("doorbell", 0.4),
    ("sip", 0.54), ("purr", 0.59), ("chicken", 0.3), ("bird_flap", 0.41), ("ui_move", 0.66), ("ui_yes", 0.27), ("ui_no", 0.32),
    ("page", 0.36), ("kiln_light", 0.41), ("kiln_open", 0.44), ("saw", 0.54), ("hammer_good", 0.96), ("hammer_bad", 0.73),
    ("place", 0.82), ("lift", 0.58), ("sign_flip", 0.7), ("sleep", 0.43), ("wake", 0.42), ("quest", 0.59), ("wish", 0.59),
    ("sit", 0.64), ("splash", 0.62), ("machine", 0.5), ("star1", 0.58), ("star2", 0.38), ("star3", 0.35), ("star4", 0.66),
    ("star5", 0.39), ("talk_low", 0.28), ("talk_mid", 0.25), ("talk_high", 0.22), ("grind", 0.35), ("brew", 0.38), ("milk", 0.3),
    ("roast_fire", 0.6), ("mill_wheel", 0.24), ("wheel_spin", 0.36), ("kettle_pour", 0.4), ("pull_pour", 0.45), ("boil", 0.5),
    ("steam_wand", 0.28), ("drip", 0.6), ("foam_rise", 0.35), ("boil_over", 0.7), ("lever", 0.75), ("ice", 0.42), ("sugar", 0.45),
    ("spice", 0.9), ("squirt", 0.5), ("dial", 0.7), ("cup_down", 0.85), ("pour_out", 0.7), ("sink", 0.55), ("rustle", 0.45),
    ("paper_found", 0.42), ("axe_hit", 0.8), ("pick_hit", 0.6), ("glint", 0.22), ("tree_creak", 0.6), ("tree_fall", 0.8), ("rock_break", 0.8), ("bounce", 0.5), ("anvil", 0.75), ("anvil_cold", 0.5), ("quench", 0.55),
    ("discover", 0.55), ("boing", 0.6), ("yawn", 0.4), ("door", 0.5), ("waterfall", 0.4), ("amb_meadow", 0.42), ("amb_forest", 0.42), ("amb_river", 0.34), ("amb_village", 0.38),
    ("amb_night", 0.34), ("amb_rain", 0.36), ("amb_cafe", 0.38), ("amb_downpour", 0.4), ("amb_wind", 0.38), ("amb_heat", 0.3),
    ("thunder_near", 0.9), ("thunder_crack", 0.9), ("thunder_far", 0.7), ("music_title", 1.0), ("music_morning", 1.0),
    ("music_day", 1.0), ("music_evening", 1.0), ("music_night", 1.0), ("music_festival", 1.0), ("music_dew", 1.0),
    ("music_errand", 1.0), ("music_porch", 1.0), ("music_stars", 1.0), ("music_forest", 1.0), ("music_rain", 1.0),
    ("music_storm", 1.0), ("music_wind", 1.0),
];

const LOOP_FADE: f32 = 0.2;
const AMBIENCE_FADE: f32 = 1.5;
const MUSIC_FADE: f32 = 2.5;
/// Seconds of quiet between two pieces of music.
const MUSIC_REST: (f32, f32) = (20.0, 40.0);
/// These go on for as long as they fit. All others are played once, to the end.
const ENDLESS: [&str; 2] = ["music_title", "music_festival"];
/// The same effect twice within this time only sounds louder, not richer.
const SAME_AGAIN: f32 = 0.035;

/// How loud the player wants things, from 0 to 1. Whatever is playing follows at once.
#[derive(Resource)]
pub struct Levels {
    pub master: f32,
    pub music: f32,
    pub effects: f32,
    pub ambience: f32,
}

impl Default for Levels {
    fn default() -> Self {
        Self { master: 0.8, music: 0.6, effects: 0.9, ambience: 0.7 }
    }
}

impl Levels {
    fn of(&self, kind: Kind) -> f32 {
        let level = match kind {
            Kind::Effect | Kind::Loop => self.effects,
            Kind::Ambience => self.ambience,
            Kind::Music => self.music,
        };
        self.master * level
    }
}

/// Sounds that last as long as something goes on. Ask for them again every frame.
#[derive(Resource, Default)]
pub struct Loops(Vec<(&'static str, f32)>);

impl Loops {
    #[cfg(feature = "dev")]
    pub fn wanted(&self) -> &[(&'static str, f32)] {
        &self.0
    }

    pub fn want(&mut self, name: &'static str, volume: f32) {
        match self.0.iter_mut().find(|(wanted, _)| *wanted == name) {
            Some(wanted) => wanted.1 = wanted.1.max(volume),
            None => self.0.push((name, volume)),
        }
    }
}

/// Every effect that was struck, for whoever films the game.
#[cfg(feature = "dev")]
#[derive(Resource, Default)]
pub struct Heard(pub Vec<(&'static str, f32, f32)>);

/// What the place and the hour sound like. Changes fade over.
#[derive(Resource, Default)]
pub struct Mood {
    /// The pieces that fit. The jukebox picks one after the other.
    pub music: Vec<&'static str>,
    /// Whatever else is playing breaks off.
    pub sudden: bool,
    pub ambience: Vec<(&'static str, f32)>,
}

/// Plays effects. It only holds `Commands`, so it fits into any system. What the player causes in the valley (`MINE`) is also heard by friends.
#[derive(SystemParam)]
pub struct Sounds<'w, 's, const MINE: bool = false> {
    commands: Commands<'w, 's>,
}

impl<const MINE: bool> Sounds<'_, '_, MINE> {
    pub fn play(&mut self, name: &str) {
        let steady = name.starts_with("ui_") || name.starts_with("star") || matches!(name, "wish" | "quest");
        self.start(name, 1.0, 1.0, if steady { 0.0 } else { 0.06 });
    }

    pub fn play_at(&mut self, name: &str, volume: f32, pitch: f32) {
        self.start(name, volume, pitch, 0.0);
    }

    fn start(&mut self, name: &str, volume: f32, pitch: f32, spread: f32) {
        match SOUNDS.iter().find(|(known, _)| *known == name) {
            Some(&(name, _)) => self.commands.queue(move |world: &mut World| {
                if MINE && !name.starts_with("ui_") {
                    world.resource_mut::<Echoes>().push(Echo::Sound { name: name.into(), volume, pitch });
                }
                strike(world, name, volume, pitch, spread);
            }),
            None => warn!("there is no sound called {name}"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Effect,
    Loop,
    Ambience,
    Music,
}

impl Kind {
    fn fade_seconds(self) -> f32 {
        match self {
            Kind::Effect | Kind::Loop => LOOP_FADE,
            Kind::Ambience => AMBIENCE_FADE,
            Kind::Music => MUSIC_FADE,
        }
    }
}

/// One sound that is playing, or waits for its file.
#[derive(Component)]
struct Voice {
    name: &'static str,
    kind: Kind,
    volume: f32,
    target: f32,
    /// From 0 to 1, on the way in or out.
    fade: f32,
    wanted: bool,
    waited: f32,
}

impl Voice {
    fn loudness(&self, levels: &Levels) -> Volume {
        let curve = (self.fade * std::f32::consts::FRAC_PI_2).sin();
        Volume::Linear(self.volume * curve * levels.of(self.kind))
    }
}

struct Sample {
    file: Handle<AudioSource>,
    gain: f32,
}

/// Empty in scripted test runs, which keeps them silent.
#[derive(Resource, Default)]
struct Bank(HashMap<&'static str, Sample>);

#[derive(Resource)]
struct Recent {
    rng: Rng,
    last: HashMap<&'static str, f32>,
}

/// The piece that played last, and how long the next one still waits.
#[derive(Resource, Default)]
struct Jukebox {
    last: Option<&'static str>,
    rest: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Levels>()
        .init_resource::<Loops>()
        .init_resource::<Mood>()
        .init_resource::<Bank>()
        .init_resource::<Jukebox>()
        .insert_resource(Recent { rng: Rng::new(0x5eed_50f7_ca11), last: HashMap::default() })
        .add_systems(PreStartup, load)
        .add_systems(PostUpdate, (follow_loops, follow_mood, follow_music, mix).chain());
}

fn load(assets: Res<AssetServer>, mut bank: ResMut<Bank>) {
    if std::env::var_os("COFFEE_DEMO").is_some() {
        return;
    }
    bank.0 = SOUNDS.iter().map(|&(name, gain)| (name, Sample { file: assets.load(format!("sounds/{name}.ogg")), gain })).collect();
}

fn strike(world: &mut World, name: &'static str, volume: f32, pitch: f32, spread: f32) {
    #[cfg(feature = "dev")]
    if let Some(mut heard) = world.get_resource_mut::<Heard>() {
        heard.0.push((name, volume, pitch));
    }
    let now = world.resource::<Time<Real>>().elapsed_secs();
    let Some(sample) = world.resource::<Bank>().0.get(name) else { return };
    let (file, volume) = (sample.file.clone(), volume * sample.gain);
    let mut recent = world.resource_mut::<Recent>();
    if recent.last.get(name).is_some_and(|last| now - last < SAME_AGAIN) {
        return;
    }
    recent.last.insert(name, now);
    let pitch = pitch * recent.rng.range(1.0 - spread, 1.0 + spread);
    let voice = Voice { name, kind: Kind::Effect, volume, target: volume, fade: 1.0, wanted: true, waited: 0.0 };
    let settings = PlaybackSettings::DESPAWN.with_volume(voice.loudness(world.resource::<Levels>())).with_speed(pitch.max(0.1));
    world.spawn((AudioPlayer::new(file), settings, voice));
}

/// Keeps exactly the wanted sounds of one kind going.
fn follow(commands: &mut Commands, bank: &Bank, voices: &mut Query<&mut Voice>, kind: Kind, wanted: &[(&'static str, f32)]) {
    for mut voice in voices.iter_mut().filter(|voice| voice.kind == kind) {
        voice.wanted = false;
    }
    for &(name, volume) in wanted {
        let Some(sample) = bank.0.get(name) else { continue };
        let target = volume * sample.gain;
        match voices.iter_mut().find(|voice| voice.kind == kind && voice.name == name) {
            Some(mut voice) => {
                voice.wanted = true;
                voice.target = target;
            }
            None => {
                begin(commands, sample, Voice { name, kind, volume: target, target, fade: 0.0, wanted: true, waited: 0.0 }, PlaybackMode::Loop);
            }
        }
    }
}

fn begin(commands: &mut Commands, sample: &Sample, voice: Voice, mode: PlaybackMode) {
    let settings = PlaybackSettings { mode, volume: Volume::SILENT, ..default() };
    commands.spawn((AudioPlayer::new(sample.file.clone()), settings, voice));
}

fn follow_loops(mut commands: Commands, bank: Res<Bank>, mut loops: ResMut<Loops>, mut voices: Query<&mut Voice>) {
    let wanted = std::mem::take(&mut loops.0);
    follow(&mut commands, &bank, &mut voices, Kind::Loop, &wanted);
}

fn follow_mood(mut commands: Commands, bank: Res<Bank>, mood: Res<Mood>, mut voices: Query<&mut Voice>) {
    follow(&mut commands, &bank, &mut voices, Kind::Ambience, &mood.ambience);
}

fn follow_music(
    mut commands: Commands,
    time: Res<Time<Real>>,
    bank: Res<Bank>,
    mood: Res<Mood>,
    mut jukebox: ResMut<Jukebox>,
    mut recent: ResMut<Recent>,
    mut voices: Query<&mut Voice>,
) {
    let (mut playing, mut leaving) = (false, false);
    for mut voice in voices.iter_mut().filter(|voice| voice.kind == Kind::Music) {
        let stays = mood.music.contains(&voice.name) || !mood.sudden && !ENDLESS.contains(&voice.name);
        voice.wanted &= stays;
        playing |= voice.wanted;
        leaving |= !voice.wanted;
    }
    if playing {
        return;
    }
    if leaving {
        jukebox.rest = 0.0;
    }
    jukebox.rest -= time.delta_secs();
    if jukebox.rest > 0.0 {
        return;
    }
    let fresh: Vec<_> = mood.music.iter().copied().filter(|&name| Some(name) != jukebox.last).collect();
    let choice = if fresh.is_empty() { &mood.music } else { &fresh };
    if choice.is_empty() {
        return;
    }
    let name = recent.rng.choose(choice);
    let Some(sample) = bank.0.get(name) else { return };
    *jukebox = Jukebox { last: Some(name), rest: recent.rng.range(MUSIC_REST.0, MUSIC_REST.1) };
    let mode = if ENDLESS.contains(&name) { PlaybackMode::Loop } else { PlaybackMode::Despawn };
    // Out of silence a piece starts with its first note, not with a fade.
    let fade = if leaving { 0.0 } else { 1.0 };
    begin(&mut commands, sample, Voice { name, kind: Kind::Music, volume: sample.gain, target: sample.gain, fade, wanted: true, waited: 0.0 }, mode);
}

fn mix(
    mut commands: Commands,
    time: Res<Time<Real>>,
    levels: Res<Levels>,
    mut voices: Query<(Entity, &mut Voice, Option<&mut AudioSink>)>,
) {
    let dt = time.delta_secs();
    for (entity, mut voice, sink) in &mut voices {
        let Some(mut sink) = sink else {
            // Without its file or a sound card an effect would wait forever, or come far too late.
            voice.waited += dt;
            if !voice.wanted || (voice.kind == Kind::Effect && voice.waited > 1.0) {
                commands.entity(entity).try_despawn();
            }
            continue;
        };
        let step = dt / voice.kind.fade_seconds();
        voice.fade = (voice.fade + if voice.wanted { step } else { -step }).clamp(0.0, 1.0);
        voice.volume += (voice.target - voice.volume) * (dt * 8.0).min(1.0);
        sink.set_volume(voice.loudness(&levels));
        if !voice.wanted && voice.fade == 0.0 {
            commands.entity(entity).try_despawn();
        }
    }
}
