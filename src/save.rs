use std::{fs, path::PathBuf};

use bevy::prelude::*;
use coffee_sim::game::Game;

use crate::Play;

/// Write this to store the game.
#[derive(Message)]
pub struct Save;

pub fn plugin(app: &mut App) {
    app.add_message::<Save>().add_systems(Update, save);
}

fn file() -> Option<PathBuf> {
    if let Some(folder) = std::env::var_os("COFFEE_DEMO") {
        return Some(PathBuf::from(folder).join("save.json"));
    }
    let home = || Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share"));
    let data = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(home)?;
    Some(data.join("coffee-game/save.json"))
}

pub fn load() -> Game {
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let Some(text) = file().and_then(|f| fs::read_to_string(f).ok()) else { return Game::new(seed) };
    serde_json::from_str(&text).unwrap_or_else(|e| {
        // Keep the unreadable save so that nothing is lost when the new game is saved.
        if let Some(file) = file() {
            let _ = fs::rename(&file, file.with_extension("broken.json"));
        }
        eprintln!("The save could not be read, starting a new game: {e}");
        Game::new(seed)
    })
}

fn save(mut requests: MessageReader<Save>, play: Res<Play>) {
    if requests.read().count() == 0 {
        return;
    }
    let Some(file) = file() else { return };
    let text = serde_json::to_string(&play.0).expect("the game state is plain data");
    let written = fs::create_dir_all(file.parent().expect("the save has a folder"))
        .and_then(|()| fs::write(file.with_extension("new"), text))
        .and_then(|()| fs::rename(file.with_extension("new"), &file));
    if let Err(e) = written {
        error!("Saving failed: {e}");
    }
}
