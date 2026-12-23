//! Where the water of the river goes, and how fast.

/// How fast it still is right at the bank.
const EDGE: f32 = 0.15;

/// A straight piece of the river.
struct Reach {
    from: (f32, f32),
    way: (f32, f32),
    long: f32,
}

pub struct River {
    reaches: Vec<Reach>,
    /// From the middle to the bank.
    half: f32,
    speed: f32,
}

impl River {
    /// The points run along the middle, downstream.
    pub fn new(points: &[(f32, f32)], half: f32, speed: f32) -> Self {
        let reach = |w: &[(f32, f32)]| {
            let (dx, dy) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let long = dx.hypot(dy).max(0.01);
            Reach { from: w[0], way: (dx / long, dy / long), long }
        };
        Self { reaches: points.windows(2).map(reach).collect(), half, speed }
    }

    /// Pixels per second. Fast in the middle, slow at the banks, and nothing away from the river.
    pub fn flow(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let near = self.reaches.iter().map(|r| {
            let (dx, dy) = (x - r.from.0, y - r.from.1);
            let along = (dx * r.way.0 + dy * r.way.1).clamp(0.0, r.long);
            ((dx - along * r.way.0).powi(2) + (dy - along * r.way.1).powi(2), r.way)
        });
        let Some((gap, way)) = near.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < (self.half * 1.4).powi(2)) else { return (0.0, 0.0) };
        let speed = self.speed * (1.0 - gap / self.half.powi(2)).max(EDGE);
        (way.0 * speed, way.1 * speed)
    }

    pub fn half(&self) -> f32 {
        self.half
    }

    /// A place in the water, by its share of the length and its share of the way from bank to bank.
    pub fn place(&self, along: f32, across: f32) -> (f32, f32) {
        let spot = along.clamp(0.0, 0.999) * self.reaches.len() as f32;
        let Reach { from, way, long } = self.reaches[spot as usize];
        let (down, side) = (spot.fract() * long, across * self.half);
        (from.0 + way.0 * down - way.1 * side, from.1 + way.1 * down + way.0 * side)
    }
}
