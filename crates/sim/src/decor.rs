//! Furniture: what it costs, where it fits, where guests can sit, and how lovely it makes the cafe.

use serde::{Deserialize, Serialize};

use crate::{
    map::{Grid, Rect},
    material::Material::{self, *},
};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Chair,
    Stool,
    Bench,
    RoundTable,
    SquareTable,
    BarrelTable,
    Parasol,
    Rug,
    Planter,
    PottedPlant,
    Hedge,
    Lamp,
    Bookshelf,
    BirdBath,
    Phonograph,
}

pub const COLORS: usize = 4;

impl Kind {
    pub const ALL: [Self; 15] = [
        Self::Chair, Self::Stool, Self::Bench, Self::RoundTable, Self::SquareTable, Self::BarrelTable, Self::Parasol, Self::Rug, Self::Planter, Self::PottedPlant, Self::Hedge,
        Self::Lamp, Self::Bookshelf, Self::BirdBath, Self::Phonograph,
    ];

    /// The sprite sheet it is drawn with.
    pub fn sheet(self) -> &'static str {
        match self {
            Self::Chair => "chair",
            Self::Stool => "stool",
            Self::Bench => "bench",
            Self::RoundTable => "table",
            Self::SquareTable => "square_table",
            Self::BarrelTable => "barrel_table",
            Self::Parasol => "parasol",
            Self::Rug => "rug",
            Self::Planter => "planter",
            Self::PottedPlant => "potted_plant",
            Self::Hedge => "hedge",
            Self::Lamp => "lamp",
            Self::Bookshelf => "bookshelf",
            Self::BirdBath => "bird_bath",
            Self::Phonograph => "phonograph",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Chair => "Chair",
            Self::Stool => "Stool",
            Self::Bench => "Bench",
            Self::RoundTable => "Round table",
            Self::SquareTable => "Table with cloth",
            Self::BarrelTable => "Barrel table",
            Self::Parasol => "Parasol",
            Self::Rug => "Woven rug",
            Self::Planter => "Flower box",
            Self::PottedPlant => "Potted plant",
            Self::Hedge => "Hedge",
            Self::Lamp => "Lantern post",
            Self::Bookshelf => "Bookshelf",
            Self::BirdBath => "Bird bath",
            Self::Phonograph => "Phonograph",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Chair | Self::Stool => "One seat. Needs a table within reach.",
            Self::Bench => "Two seats. Needs a table within reach.",
            Self::RoundTable | Self::SquareTable | Self::BarrelTable => "Makes the chairs around it usable.",
            Self::Parasol => "Goes over a table.",
            Self::Rug => "Lies flat. Everything fits on top.",
            Self::Lamp => "Shines at night.",
            _ => "Makes people want to stay.",
        }
    }

    pub fn cost(self) -> &'static [(Material, u32)] {
        match self {
            Self::Chair => &[(Wood, 2)],
            Self::Stool => &[(Wood, 1), (Flower, 1)],
            Self::Bench => &[(Wood, 3), (Stone, 1)],
            Self::RoundTable => &[(Wood, 4)],
            Self::SquareTable => &[(Wood, 3), (Flower, 2)],
            Self::BarrelTable => &[(Wood, 3), (Stone, 1)],
            Self::Parasol => &[(Wood, 3), (Berry, 2)],
            Self::Rug => &[(Flower, 3), (Berry, 3)],
            Self::Planter => &[(Wood, 2), (Flower, 2)],
            Self::PottedPlant => &[(Clay, 2), (Flower, 1)],
            Self::Hedge => &[(Flower, 1), (Berry, 1), (Wood, 1)],
            Self::Lamp => &[(Stone, 3), (Glowcap, 2)],
            Self::Bookshelf => &[(Wood, 7)],
            Self::BirdBath => &[(Stone, 6)],
            Self::Phonograph => &[(Wood, 5), (Stone, 2), (Glowcap, 2)],
        }
    }

    fn charm(self) -> f32 {
        match self {
            Self::Chair | Self::Stool => 1.0,
            Self::Bench | Self::RoundTable | Self::BarrelTable | Self::Hedge => 2.0,
            Self::SquareTable | Self::Planter | Self::PottedPlant => 3.0,
            Self::Parasol | Self::Rug | Self::Lamp => 4.0,
            Self::Bookshelf | Self::BirdBath => 6.0,
            Self::Phonograph => 9.0,
        }
    }

    /// Half the width and the depth of the space it takes on the floor.
    fn footprint(self) -> (i32, i32) {
        match self {
            Self::Chair | Self::Stool => (7, 6),
            Self::Bench => (22, 7),
            Self::RoundTable => (12, 9),
            Self::SquareTable => (20, 10),
            Self::BarrelTable => (10, 8),
            Self::Parasol => (4, 4),
            Self::Rug => (48, 48),
            Self::Planter => (16, 8),
            Self::PottedPlant => (8, 7),
            Self::Hedge => (18, 8),
            Self::Lamp => (4, 4),
            Self::Bookshelf => (23, 8),
            Self::BirdBath => (10, 8),
            Self::Phonograph => (12, 8),
        }
    }

    pub fn is_flat(self) -> bool {
        self == Self::Rug
    }

    pub fn is_table(self) -> bool {
        matches!(self, Self::RoundTable | Self::SquareTable | Self::BarrelTable)
    }

    /// Where people sit, sideways from the middle.
    pub fn seats(self) -> &'static [i32] {
        match self {
            Self::Chair | Self::Stool => &[0],
            Self::Bench => &[-11, 11],
            _ => &[],
        }
    }

    /// Chairs can be squeezed past and rugs walked over.
    pub fn is_solid(self) -> bool {
        !self.is_flat() && self.seats().is_empty() && self != Self::Parasol
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub kind: Kind,
    pub color: u8,
    pub quality: f32,
    pub x: i32,
    pub y: i32,
}

impl Piece {
    pub fn rect(&self) -> Rect {
        let (half, depth) = self.kind.footprint();
        (self.x - half, self.y - depth, self.x + half, self.y)
    }

    fn worth(&self) -> f32 {
        self.kind.charm() * (0.6 + 0.6 * self.quality)
    }
}

const fn piece(kind: Kind, color: u8, x: i32, y: i32) -> Piece {
    Piece { kind, color, quality: 0.5, x, y }
}

/// How the cafe is furnished when you find it.
pub fn starting() -> Vec<Piece> {
    let mut pieces = vec![
        piece(Kind::Rug, 0, 1382, 859), piece(Kind::PottedPlant, 1, 1532, 760), piece(Kind::Lamp, 3, 1180, 880), piece(Kind::Lamp, 3, 1584, 1008), piece(Kind::Planter, 0, 1218, 1044),
        piece(Kind::Parasol, 1, 1252, 946), piece(Kind::Parasol, 1, 1452, 946),
    ];
    for (x, y) in [(1252, 950), (1352, 1000), (1452, 950), (1492, 838)] {
        pieces.extend([piece(Kind::RoundTable, 2, x, y), piece(Kind::Chair, 0, x - 28, y - 4), piece(Kind::Chair, 0, x + 28, y - 4)]);
    }
    pieces
}

/// Where decoration counts towards the charm of the cafe.
pub const GROUNDS: Rect = (1100, 690, 1670, 1100);
const TABLE_REACH: f32 = 46.0;

fn overlap(a: Rect, b: Rect) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

fn next_to(seat: (i32, i32), table: &Piece) -> bool {
    ((seat.0 - table.x) as f32).hypot((seat.1 - table.y) as f32) < TABLE_REACH
}

/// Seats with a table in reach, as map points.
pub fn seats(pieces: &[Piece]) -> Vec<(i32, i32)> {
    let tables: Vec<&Piece> = pieces.iter().filter(|p| p.kind.is_table()).collect();
    pieces
        .iter()
        .flat_map(|p| p.kind.seats().iter().map(move |dx| (p.x + dx, p.y + 1)))
        .filter(|&seat| tables.iter().any(|table| next_to(seat, table)))
        .collect()
}

/// More of the same helps less and less. Tables and chairs of one colour belong together and count extra.
pub fn charm(pieces: &[Piece]) -> f32 {
    let here: Vec<&Piece> = pieces.iter().filter(|p| overlap(p.rect(), GROUNDS)).collect();
    let variety: f32 = Kind::ALL
        .iter()
        .map(|kind| {
            let mut worth: Vec<f32> = here.iter().filter(|p| p.kind == *kind).map(|p| p.worth()).collect();
            worth.sort_by(|a, b| b.total_cmp(a));
            worth.iter().zip(0..).map(|(w, n)| w * 0.75f32.powi(n)).sum::<f32>()
        })
        .sum();
    let sets = here.iter().filter(|p| p.kind.is_table()).filter(|table| {
        let mut chairs = here.iter().filter(|p| !p.kind.seats().is_empty() && next_to((p.x, p.y), table)).peekable();
        chairs.peek().is_some() && chairs.all(|c| c.color == table.color)
    });
    variety + 2.0 * sets.count() as f32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Misfit {
    /// Water, walls, or another piece.
    Taken,
    /// Something could no longer be reached.
    InTheWay,
}

/// Blocks the floor for everything that people have to walk around.
pub fn furnish(grid: &mut Grid, pieces: &[Piece]) {
    grid.furnish(pieces.iter().filter(|p| p.kind.is_solid()).map(Piece::rect));
}

/// Whether the piece can stand there, next to the others. `needed` are the points that must stay reachable from the first one.
pub fn fits(grid: &mut Grid, others: &[Piece], new: &Piece, needed: &[(f32, f32)]) -> Result<(), Misfit> {
    if !grid.is_ground(new.rect()) {
        return Err(Misfit::Taken);
    }
    let same_floor = |p: &&Piece| p.kind.is_flat() == new.kind.is_flat() && (p.kind == Kind::Parasol) == (new.kind == Kind::Parasol);
    if others.iter().filter(same_floor).any(|p| overlap(p.rect(), new.rect())) {
        return Err(Misfit::Taken);
    }
    if !new.kind.is_solid() {
        return Ok(());
    }
    let mut all = others.to_vec();
    all.push(*new);
    furnish(grid, &all);
    let reach = grid.reach(needed[0]);
    let open = needed.iter().copied().chain(seats(&all).into_iter().map(|(x, y)| (x as f32, y as f32))).all(|p| grid.is_reached(&reach, p));
    furnish(grid, others);
    if open { Ok(()) } else { Err(Misfit::InTheWay) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chairs_need_a_table() {
        assert_eq!(seats(&starting()).len(), 8);
        assert!(seats(&[piece(Kind::Bench, 0, 100, 100)]).is_empty());
        assert_eq!(seats(&[piece(Kind::Bench, 0, 100, 100), piece(Kind::SquareTable, 0, 100, 124)]).len(), 2);
    }

    #[test]
    fn variety_and_matching_colours_beat_a_pile_of_chairs() {
        let chairs: Vec<Piece> = (0..20).map(|i| piece(Kind::Chair, 0, 1200 + i * 16, 900)).collect();
        assert!(charm(&chairs) < 5.0);
        let mut cafe = starting();
        let before = charm(&cafe);
        cafe.iter_mut().for_each(|p| p.color = 0);
        assert!(charm(&cafe) > before + 5.0);
    }

    #[test]
    fn furniture_must_not_wall_anything_in() {
        let mut rows = vec![".".repeat(40); 40];
        (0..40).filter(|y| !(19..22).contains(y)).for_each(|y| rows[y].replace_range(20..21, "#"));
        let mut grid = Grid::new(&rows, 4.0);
        let needed = [(20.0, 80.0), (140.0, 80.0)];
        let door = piece(Kind::Planter, 0, 84, 88);
        assert_eq!(fits(&mut grid, &[], &Piece { x: 40, ..door }, &needed), Ok(()));
        assert_eq!(fits(&mut grid, &[], &door, &needed), Err(Misfit::InTheWay));
        assert_eq!(fits(&mut grid, &[], &Piece { y: 40, ..door }, &needed), Err(Misfit::Taken));
        assert_eq!(fits(&mut grid, &[Piece { x: 40, ..door }], &Piece { x: 50, ..door }, &needed), Err(Misfit::Taken));
    }
}
