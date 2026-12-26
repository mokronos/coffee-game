//! Two games can only be played together if they follow the same rules, so everything that decides about them goes into one number.

use std::{fs, path::Path};

const RULES: [&str; 6] = ["assets/world.json", "assets/sheets.json", "crates/net/src", "crates/sim/src", "src/guests.rs", "src/together"];

fn read(path: &Path, all: &mut Vec<u8>) {
    if path.is_dir() {
        let mut inside: Vec<_> = fs::read_dir(path).expect("the folder is there").flatten().map(|entry| entry.path()).collect();
        inside.sort();
        inside.iter().for_each(|path| read(path, all));
    } else {
        all.extend(fs::read(path).expect("the file can be read"));
    }
}

fn main() {
    let mut all = Vec::new();
    for path in RULES {
        println!("cargo::rerun-if-changed={path}");
        read(Path::new(path), &mut all);
    }
    // FNV-1a
    let rules = all.iter().filter(|byte| **byte != b'\r').fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ *byte as u64).wrapping_mul(0x100_0000_01b3));
    println!("cargo::rustc-env=RULES={rules}");
}
