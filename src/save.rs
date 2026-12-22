use std::{fs, path::PathBuf};

use bevy::{prelude::*, window::WindowCloseRequested};
use coffee_sim::game::Game;
use serde::Serialize;

use crate::{Mode, Play};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (every_hour.run_if(in_state(Mode::World)), at_the_end));
}

fn folder() -> Option<PathBuf> {
    if let Some(folder) = std::env::var_os("COFFEE_DEMO") {
        return Some(folder.into());
    }
    let home = || Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share"));
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(home)?;
    Some(data.join("coffee-game"))
}

pub fn read(name: &str) -> Option<String> {
    fs::read_to_string(folder()?.join(name)).ok()
}

pub fn write(name: &str, value: &impl Serialize) {
    let Some(folder) = folder() else { return };
    let text = serde_json::to_string(value).expect("saved things are plain data");
    let fresh = folder.join(format!("{name}.new"));
    let written = fs::create_dir_all(&folder).and_then(|()| fs::write(&fresh, text)).and_then(|()| fs::rename(&fresh, folder.join(name)));
    if let Err(e) = written {
        error!("Saving {name} failed: {e}");
    }
}

pub fn exists() -> bool {
    folder().is_some_and(|f| f.join("save.json").exists())
}

pub fn new_game() -> Game {
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    Game::new(seed)
}

/// Puts the save aside under another name, so that nothing is ever lost.
pub fn set_aside(name: &str) {
    if let Some(folder) = folder() {
        let _ = fs::rename(folder.join("save.json"), folder.join(name));
    }
}

pub fn load() -> Game {
    let Some(text) = read("save.json") else { return new_game() };
    serde_json::from_str(&text).unwrap_or_else(|e| {
        set_aside("save.broken.json");
        eprintln!("The save could not be read, starting a new game: {e}");
        new_game()
    })
}

pub fn store(play: &Play) {
    write("save.json", &play.0);
}

fn every_hour(play: Res<Play>, mut last: Local<Option<u32>>) {
    let hour = play.hour as u32;
    if last.replace(hour).is_some_and(|last| last != hour) {
        store(&play);
    }
}

fn at_the_end(mut closing: MessageReader<WindowCloseRequested>, mode: Res<State<Mode>>, play: Res<Play>) {
    if closing.read().count() > 0 && !matches!(**mode, Mode::Loading | Mode::Title | Mode::Story) {
        store(&play);
    }
}
