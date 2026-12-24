//! Where people can walk. Coordinates are map pixels, y pointing down.

use std::{cmp::Reverse, collections::BinaryHeap};

pub struct Grid {
    pub cell: f32,
    width: usize,
    /// Walls and water, without anything the player has put up.
    ground: Vec<bool>,
    walls: Vec<bool>,
    water: Vec<bool>,
    falls: Vec<bool>,
    /// How many cells it is from water to the closest bank.
    depth: Vec<u8>,
}

type Point = (f32, f32);
/// Left, top, right, bottom.
pub type Rect = (i32, i32, i32, i32);

impl Grid {
    /// Rows of `#` for walls, `v` for falling water, `~` for water, `-` for a bridge over water and anything else for ground.
    pub fn new(rows: &[impl AsRef<str>], cell: f32) -> Self {
        let cells = |kinds: &[u8]| -> Vec<bool> { rows.iter().flat_map(|row| row.as_ref().bytes().map(|b| kinds.contains(&b))).collect() };
        let ground = cells(b"#~v");
        let (width, water, falls) = (rows[0].as_ref().len(), cells(b"~-"), cells(b"v"));
        let mut depth: Vec<u8> = cells(b"~-v").iter().map(|&w| if w { u8::MAX } else { 0 }).collect();
        // Once down the map and once up again finds the closest bank of every cell.
        for down in [true, false] {
            for k in 0..depth.len() {
                let i = if down { k } else { depth.len() - 1 - k };
                let (x, y) = (i % width, i / width);
                let beside = if down { [(x > 0).then(|| i - 1), (y > 0).then(|| i - width)] } else { [(x + 1 < width).then(|| i + 1), (y + 1 < rows.len()).then(|| i + width)] };
                let near = beside.into_iter().flatten().map(|j| depth[j]).min().unwrap_or(u8::MAX);
                depth[i] = depth[i].min(near.saturating_add(1));
            }
        }
        Self { cell, width, walls: ground.clone(), ground, water, falls, depth }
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
    pub fn blocks(&self, at: Point, half: f32, depth: f32) -> bool {
        Self::outline(at, half, depth).into_iter().any(|p| self.is_outside(p) || self.walls[self.index(p)])
    }

    /// The same for somebody who does not mind water.
    pub fn blocks_swimmer(&self, at: Point, half: f32, depth: f32) -> bool {
        Self::outline(at, half, depth).into_iter().any(|p| self.is_outside(p) || self.walls[self.index(p)] && !self.water[self.index(p)])
    }

    fn outline((x, y): Point, half: f32, depth: f32) -> [Point; 6] {
        [(x - half, y), (x + half, y), (x, y), (x - half, y - depth), (x + half, y - depth), (x, y - depth)]
    }

    /// Whether there is nothing but water around the point.
    pub fn is_water(&self, (x, y): Point, half: f32) -> bool {
        [(x - half, y), (x + half, y), (x, y - half), (x, y + half)].into_iter().all(|p| !self.is_outside(p) && self.water[self.index(p)])
    }

    /// Where falling water lands that goes over the edge at this place.
    pub fn below_fall(&self, (x, y): Point) -> Option<Point> {
        let first = self.index((x, y));
        self.falls[first].then(|| {
            let cells = (first..self.falls.len()).step_by(self.width).take_while(|&i| self.falls[i]).count();
            (x, ((y / self.cell).floor() + cells as f32) * self.cell)
        })
    }

    fn is_outside(&self, (x, y): Point) -> bool {
        x < 0.0 || y < 0.0 || x >= self.width as f32 * self.cell || y >= self.height() as f32 * self.cell
    }

    /// How far it is from here to the closest bank, or 0 on land.
    pub fn depth(&self, at: Point) -> f32 {
        self.depth[self.index(at)] as f32 * self.cell
    }

    /// Below the planks of a bridge.
    pub fn is_below_bridge(&self, at: Point) -> bool {
        let i = self.index(at);
        self.water[i] && !self.walls[i]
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
        let door = stands[world.spots.iter().position(|s| s.kind == "Way").unwrap()];
        let inside = grid.reach(door);
        for (spot, stand) in world.spots.iter().zip(&stands) {
            let reach = if ["Way", "WaterBed", "Mirror"].contains(&spot.kind.as_str()) { &inside } else { &reach };
            assert!(grid.is_reached(reach, *stand), "{} {} at {stand:?} is cut off", spot.kind, spot.index);
        }
        for seat in decor::seats(&pieces) {
            assert!(grid.is_reached(&reach, (seat.0 as f32, seat.1 as f32)), "seat {seat:?}");
        }
    }

    #[test]
    fn water_gets_deep_and_bridges_can_be_walked_and_swum_under() {
        let rows = [".~~~~~.", ".~~~~~.", ".-----.", ".~~~~~."];
        let grid = Grid::new(&rows, 4.0);
        assert_eq!([2.0, 6.0, 14.0].map(|x| grid.depth((x, 2.0))), [0.0, 4.0, 12.0]);
        assert!(!grid.blocks((14.0, 10.0), 1.0, 1.0) && grid.blocks((14.0, 2.0), 1.0, 1.0) && !grid.blocks_swimmer((14.0, 2.0), 1.0, 1.0));
        assert!(grid.is_below_bridge((14.0, 10.0)) && !grid.is_below_bridge((14.0, 2.0)) && !grid.is_below_bridge((2.0, 10.0)));
    }

    #[test]
    fn a_waterfall_only_goes_down() {
        let rows = ["#~~~~~#", "#vvvvv#", "#vvvvv#", "#~~~~~#", "#~~~~~#"];
        let grid = Grid::new(&rows, 4.0);
        assert_eq!(grid.below_fall((14.0, 5.0)), Some((14.0, 12.0)));
        assert_eq!(grid.below_fall((14.0, 2.0)), None);
        assert!(grid.blocks_swimmer((14.0, 11.0), 1.0, 1.0) && !grid.blocks_swimmer((14.0, 15.0), 1.0, 1.0));
        assert!(grid.depth((14.0, 13.0)) > 4.0);
    }

    #[test]
    fn paths_go_around_walls() {
        let rows = ["...........", "...........", "########...", "########...", "...........", "...........", "..........."];
        let grid = Grid::new(&rows, 4.0);
        let path = grid.path((4.0, 5.0), (4.0, 22.0)).unwrap();
        assert!(path.iter().any(|p| p.0 > 32.0));
        assert_eq!(*path.last().unwrap(), (4.0, 22.0));
    }
}
