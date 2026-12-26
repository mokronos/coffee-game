//! Save games: ten places for them, kept up to date on their own.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use bevy::prelude::*;
use coffee_sim::{game::Game, skills::Which};
use serde::Serialize;

use crate::{Mode, Play};

pub const SLOTS: usize = 10;
const EVERY: Duration = Duration::from_secs(30);

pub enum Slot {
    Empty,
    Taken { day: u32, coins: u32, level: u32, kept: SystemTime },
    /// There is a file, but it makes no sense.
    Broken,
}

#[derive(Resource)]
pub struct Saves {
    pub slots: Vec<Slot>,
    /// The one that is played, unless it is the valley of somebody else.
    pub current: Option<usize>,
}

/// Another valley than before lies behind the title.
#[derive(Event)]
pub struct Opened;

impl Saves {
    fn find() -> Self {
        let mut saves = Self { slots: Vec::new(), current: None };
        saves.look();
        saves.current = saves.newest().or(saves.free()).or(Some(0));
        saves
    }

    pub fn look(&mut self) {
        self.slots = (0..SLOTS).map(peek).collect();
    }

    pub fn newest(&self) -> Option<usize> {
        let kept = |i: usize| match self.slots[i] {
            Slot::Taken { kept, .. } => Some((kept, i)),
            _ => None,
        };
        (0..SLOTS).filter_map(kept).max().map(|(_, i)| i)
    }

    pub fn free(&self) -> Option<usize> {
        self.slots.iter().position(|slot| matches!(slot, Slot::Empty))
    }

    /// Takes a save off the list. The file stays under another name, so that nothing is ever lost.
    pub fn put_away(&mut self, slot: usize) {
        if let Some(folder) = folder() {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let to = folder.join(format!("removed_{now}_{}", name(slot)));
            if let Err(e) = fs::rename(folder.join(name(slot)), to) {
                error!("Putting away save {slot} failed: {e}");
            }
        }
        self.look();
    }

    pub fn store(&self, play: &Play) {
        if let Some(slot) = self.current {
            write(&name(slot), &play.0);
        }
    }
}

pub fn plugin(app: &mut App) {
    let saves = Saves::find();
    app.insert_resource(Play(saves.current.and_then(load).unwrap_or_else(new_game)))
        .insert_resource(saves)
        .add_systems(Update, now_and_then.run_if(is_playing))
        .add_systems(Last, at_the_end.run_if(is_playing).run_if(on_message::<AppExit>));
}

fn is_playing(mode: Res<State<Mode>>) -> bool {
    !matches!(**mode, Mode::Loading | Mode::Title | Mode::Story)
}

fn name(slot: usize) -> String {
    if slot == 0 { "save.json".into() } else { format!("save_{}.json", slot + 1) }
}

fn peek(slot: usize) -> Slot {
    let file = folder().map(|folder| folder.join(name(slot)));
    let Some(kept) = file.and_then(|file| fs::metadata(file).ok()).and_then(|about| about.modified().ok()) else { return Slot::Empty };
    load(slot).map_or(Slot::Broken, |game| Slot::Taken { day: game.day, coins: game.coins, level: game.skills.level(Which::Great).level, kept })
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

pub fn new_game() -> Game {
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    Game::new(seed)
}

pub fn load(slot: usize) -> Option<Game> {
    serde_json::from_str(&read(&name(slot))?).inspect_err(|e| warn!("Save {slot} cannot be read: {e}")).ok()
}

fn now_and_then(time: Res<Time<Real>>, saves: Res<Saves>, play: Res<Play>, mut since: Local<Duration>) {
    *since += time.delta();
    if *since >= EVERY {
        *since = Duration::ZERO;
        saves.store(&play);
    }
}

pub fn at_the_end(saves: Res<Saves>, play: Res<Play>) {
    saves.store(&play);
}
