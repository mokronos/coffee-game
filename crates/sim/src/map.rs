//! Where people can walk. Coordinates are map pixels, y pointing down.

use std::{cmp::Reverse, collections::BinaryHeap};

pub struct Grid {
    pub cell: f32,
    width: usize,
    walls: Vec<bool>,
}

type Point = (f32, f32);

impl Grid {
    /// Rows of `#` for walls and `.` for ground.
    pub fn new(rows: &[impl AsRef<str>], cell: f32) -> Self {
        let walls = rows.iter().flat_map(|row| row.as_ref().bytes().map(|b| b == b'#')).collect();
        Self { cell, width: rows[0].as_ref().len(), walls }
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
    fn everything_in_the_valley_can_be_reached() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/world.json");
        let world: World = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let grid = Grid::new(&world.walls, world.cell);
        let entrance = world.spots.iter().find(|s| s.kind == "Entrance").unwrap();
        for spot in &world.spots {
            let (x, y) = (spot.stand_x, spot.stand_y);
            let path = grid.path((entrance.stand_x, entrance.stand_y), (x, y));
            let path = path.unwrap_or_else(|| panic!("{} {} is cut off", spot.kind, spot.index));
            let last = path[path.len().saturating_sub(2)];
            let near = grid.nearest_open((x, y)).map(|i| grid.center(i)).unwrap();
            assert!((near.0 - x).hypot(near.1 - y) < 14.0, "{} {} has no room to stand, path ends {last:?}", spot.kind, spot.index);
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
