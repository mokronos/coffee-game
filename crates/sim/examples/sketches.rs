//! Pours every latte pattern once and keeps the pictures the game shows and compares with.

use coffee_sim::latte::Pattern;

fn main() {
    let pour = |p: Pattern| std::thread::spawn(move || p.film().concat());
    let bytes: Vec<u8> = Pattern::ALL.map(pour).into_iter().flat_map(|p| p.join().unwrap()).map(|m| (m * 255.0) as u8).collect();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/sketches.bin"), bytes).unwrap();
}
