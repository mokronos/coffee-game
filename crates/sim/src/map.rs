//! Where people can walk. Coordinates are map pixels, y pointing down.

use std::{cmp::Reverse, collections::BinaryHeap};

pub struct Grid {
    pub cell: f32,
    width: usize,
    /// Walls and water, without anything the player has put up.
    ground: Vec<bool>,
    walls: Vec<bool>,
    water: Vec<bool>,
}

type Point = (f32, f32);
/// Left, top, right, bottom.
pub type Rect = (i32, i32, i32, i32);

impl Grid {
    /// Rows of `#` for walls, `~` for water and anything else for ground.
    pub fn new(rows: &[impl AsRef<str>], cell: f32) -> Self {
        let cells = |kinds: &[u8]| -> Vec<bool> { rows.iter().flat_map(|row| row.as_ref().bytes().map(|b| kinds.contains(&b))).collect() };
        let ground = cells(b"#~");
        Self { cell, width: rows[0].as_ref().len(), walls: ground.clone(), ground, water: cells(b"~") }
    }

    fn cells(&self, (x0, y0, x1, y1): Rect) -> impl Iterator<Item = usize> + use<> {
        let (cell, width, height) = (self.cell, self.width, self.height());
        let span = move |a: i32, b: i32, end: usize| ((a as f32 / cell).round().max(0.0) as usize)..((b as f32 / cell).round().max(0.0) as usize).min(end);
        span(y0, y1, height).flat_map(move |y| span(x0, x1, width).map(move |x| y * width + x))
    }

    /// Replaces everything the player has put up.
    pub fn furnish(&mut self, rects: impl Iterator<Item = Rect>) {
        self.walls.clone_from(&self.ground);
        for rect in rects {
            self.cells(rect).for_each(|i| self.walls[i] = true);
        }
    }

    pub fn is_ground(&self, rect: Rect) -> bool {
        self.cells(rect).all(|i| !self.ground[i])
    }

    /// Marks every cell that can be walked to.
    pub fn reach(&self, from: Point) -> Vec<bool> {
        let mut seen = vec![false; self.walls.len()];
        let mut next: Vec<usize> = self.nearest_open(from).into_iter().collect();
        while let Some(i) = next.pop() {
            if seen[i] || !self.is_open(i) {
                continue;
            }
            seen[i] = true;
            let (x, y) = (i % self.width, i / self.width);
            next.extend([(x > 0).then(|| i - 1), (x + 1 < self.width).then(|| i + 1), (y > 0).then(|| i - self.width), (y + 1 < self.height()).then(|| i + self.width)].into_iter().flatten());
        }
        seen
    }

    /// Whether there is reachable room to stand right at the point.
    pub fn is_reached(&self, reach: &[bool], at: Point) -> bool {
        let i = self.index(at);
        let (cx, cy) = ((i % self.width) as i32, (i / self.width) as i32);
        let near = (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (cx + dx, cy + dy)));
        near.filter(|&(x, y)| x >= 0 && y >= 0 && x < self.width as i32 && y < self.height() as i32).any(|(x, y)| {
            let j = y as usize * self.width + x as usize;
            let (px, py) = self.center(j);
            reach[j] && (px - at.0).hypot(py - at.1) < 14.0
        })
    }

    fn height(&self) -> usize {
        self.walls.len() / self.width
    }

    fn index(&self, (x, y): Point) -> usize {
        let x = ((x / self.cell).max(0.0) as usize).min(self.width - 1);
        let y = ((y / self.cell).max(0.0) as usize).min(self.height() - 1);
        y * self.width + x
    }

    fn center(&self, i: usize) -> Point {
        (((i % self.width) as f32 + 0.5) * self.cell, ((i / self.width) as f32 + 0.5) * self.cell)
    }

    /// Whether a body `half` wide and `depth` deep, standing at the point, touches a wall.
    pub fn blocks(&self, (x, y): Point, half: f32, depth: f32) -> bool {
        [(x - half, y), (x + half, y), (x, y), (x - half, y - depth), (x + half, y - depth), (x, y - depth)]
            .into_iter()
            .any(|p| p.0 < 0.0 || p.1 < 0.0 || self.walls[self.index(p)])
    }

    /// The same for somebody who swims, and who can climb out everywhere.
    pub fn blocks_swimmer(&self, (x, y): Point, half: f32) -> bool {
        [(x - half, y), (x + half, y), (x, y)].into_iter().any(|p| p.0 < 0.0 || p.1 < 0.0 || self.walls[self.index(p)] && !self.water[self.index(p)])
    }

    /// Whether there is nothing but water around the point.
    pub fn is_water(&self, (x, y): Point, half: f32) -> bool {
        [(x - half, y), (x + half, y), (x, y - half), (x, y + half)].into_iter().all(|p| p.0 >= 0.0 && p.1 >= 0.0 && self.water[self.index(p)])
    }

    fn is_open(&self, i: usize) -> bool {
        !self.blocks(self.center(i), self.cell * 0.9, self.cell * 0.9)
    }

    fn nearest_open(&self, at: Point) -> Option<usize> {
        let i = self.index(at);
        let (cx, cy) = ((i % self.width) as i32, (i / self.width) as i32);
        (0..8i32).find_map(|r| {
            (-r..=r)
                .flat_map(|dy| (-r..=r).map(move |dx| (dx, dy)))
                .filter(|(dx, dy)| dx.abs().max(dy.abs()) == r)
                .map(|(dx, dy)| (cx + dx, cy + dy))
                .filter(|&(x, y)| x >= 0 && y >= 0 && x < self.width as i32 && y < self.height() as i32)
                .map(|(x, y)| y as usize * self.width + x as usize)
                .find(|&j| self.is_open(j))
        })
    }

    fn sees(&self, a: Point, b: Point) -> bool {
        let steps = ((b.0 - a.0).hypot(b.1 - a.1) / (self.cell * 0.5)).ceil() as usize;
        (0..=steps).all(|s| {
            let t = s as f32 / steps.max(1) as f32;
            self.is_open(self.index((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)))
        })
    }

    /// Corner points from one place to another, ending exactly at `to`.
    pub fn path(&self, from: Point, to: Point) -> Option<Vec<Point>> {
        let (start, goal) = (self.nearest_open(from)?, self.nearest_open(to)?);
        let (w, h) = (self.width as i32, self.height() as i32);
        let far = |i: usize| {
            let dx = (i % self.width).abs_diff(goal % self.width) as u32;
            let dy = (i / self.width).abs_diff(goal / self.width) as u32;
            10 * dx.max(dy) + 4 * dx.min(dy)
        };
        let mut cost = vec![u32::MAX; self.walls.len()];
        let mut came = vec![usize::MAX; self.walls.len()];
        let mut open = BinaryHeap::from([Reverse((far(start), start))]);
        cost[start] = 0;
        while let Some(Reverse((_, i))) = open.pop() {
            if i == goal {
                break;
            }
            let (x, y) = ((i % self.width) as i32, (i / self.width) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let n = (ny * w + nx) as usize;
                let next = cost[i] + if dx != 0 && dy != 0 { 14 } else { 10 };
                if next < cost[n] && self.is_open(n) {
                    cost[n] = next;
                    came[n] = i;
                    open.push(Reverse((next + far(n), n)));
                }
            }
        }
        if cost[goal] == u32::MAX {
            return None;
        }
        let mut cells = vec![goal];
        while let Some(&last) = cells.last().filter(|&&c| c != start) {
            cells.push(came[last]);
        }
        cells.reverse();
        let points: Vec<Point> = cells.into_iter().map(|i| self.center(i)).collect();
        let mut path = Vec::new();
        let mut here = 0;
        while here + 1 < points.len() {
            let limit = (here + 60).min(points.len() - 1);
            here = (here + 1..=limit).rev().find(|&j| self.sees(points[here], points[j])).unwrap_or(here + 1);
            path.push(points[here]);
        }
        path.push(to);
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decor;

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Spot {
        kind: String,
        index: usize,
        stand_x: f32,
        stand_y: f32,
    }

    #[derive(serde::Deserialize)]
    struct World {
        walls: Vec<String>,
        cell: f32,
        spots: Vec<Spot>,
    }

    #[test]
    fn everything_in_the_furnished_valley_can_be_reached() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world.json");
        let world: World = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let mut grid = Grid::new(&world.walls, world.cell);
        let stands: Vec<Point> = world.spots.iter().map(|s| (s.stand_x, s.stand_y)).collect();
        let pieces = decor::starting();
        for (i, piece) in pieces.iter().enumerate() {
            let entrance = stands[world.spots.iter().position(|s| s.kind == "Entrance").unwrap()];
            assert_eq!(decor::fits(&mut grid, &pieces[..i], piece, &[entrance]), Ok(()), "{piece:?}");
        }
        decor::furnish(&mut grid, &pieces);
        let reach = grid.reach(stands[world.spots.iter().position(|s| s.kind == "Entrance").unwrap()]);
        for (spot, stand) in world.spots.iter().zip(&stands) {
            assert!(grid.is_reached(&reach, *stand), "{} {} at {stand:?} is cut off", spot.kind, spot.index);
        }
        for seat in decor::seats(&pieces) {
            assert!(grid.is_reached(&reach, (seat.0 as f32, seat.1 as f32)), "seat {seat:?}");
        }
    }

    #[test]
    fn paths_go_around_walls() {
        let rows = ["..........", "..........", "########..", "########..", "..........", "..........", ".........."];
        let grid = Grid::new(&rows, 4.0);
        let path = grid.path((4.0, 5.0), (4.0, 22.0)).unwrap();
        assert!(path.iter().any(|p| p.0 > 32.0));
        assert_eq!(*path.last().unwrap(), (4.0, 22.0));
    }
}
