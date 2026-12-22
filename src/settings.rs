use bevy::{prelude::*, window::WindowMode};
use serde::{Deserialize, Serialize};

use crate::{save, sound::Levels};

pub const STEPS: u8 = 10;
pub const TEXT_SPEEDS: [(&str, f32); 4] = [("slow", 28.0), ("normal", 55.0), ("fast", 110.0), ("at once", 1e6)];

/// Volumes go from 0 to `STEPS`.
#[derive(Resource, Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub master: u8,
    pub music: u8,
    pub effects: u8,
    pub ambience: u8,
    pub fullscreen: bool,
    pub text_speed: usize,
    pub shake: bool,
    /// Whether an arrow and a line of text point to the next useful thing to do.
    pub arrow: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { master: 8, music: 6, effects: 9, ambience: 7, fullscreen: false, text_speed: 1, shake: true, arrow: false }
    }
}

pub fn plugin(app: &mut App) {
    let settings: Settings = save::read("settings.json").and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
    app.insert_resource(settings).add_systems(Update, apply.run_if(resource_changed::<Settings>));
}

fn apply(settings: Res<Settings>, mut levels: ResMut<Levels>, mut window: Single<&mut Window>) {
    let volume = |steps: u8| steps as f32 / STEPS as f32;
    levels.master = volume(settings.master);
    levels.music = volume(settings.music);
    levels.effects = volume(settings.effects);
    levels.ambience = volume(settings.ambience);
    let mode = if settings.fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    if window.mode != mode {
        window.mode = mode;
    }
    if !settings.is_added() {
        save::write("settings.json", &*settings);
    }
}
