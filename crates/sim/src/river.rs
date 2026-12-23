//! Where the water of the river goes, and how fast.

/// How fast it still is right at the bank.
const EDGE: f32 = 0.15;

pub struct River {
    points: Vec<(f32, f32)>,
    /// From the middle to the bank.
    half: f32,
    speed: f32,
}

impl River {
    /// The points run along the middle, downstream.
    pub fn new(points: Vec<(f32, f32)>, half: f32, speed: f32) -> Self {
        Self { points, half, speed }
    }

    /// Pixels per second. Fast in the middle, slow at the banks, and nothing away from the river.
    pub fn flow(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let near = self.points.windows(2).map(|w| {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            let (dx, dy) = (x1 - x0, y1 - y0);
            let long = dx.hypot(dy).max(0.01);
            let share = (((x - x0) * dx + (y - y0) * dy) / (long * long)).clamp(0.0, 1.0);
            ((x0 + share * dx - x).hypot(y0 + share * dy - y), (dx / long, dy / long))
        });
        let Some((gap, way)) = near.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < self.half * 1.4) else { return (0.0, 0.0) };
        let speed = self.speed * (1.0 - (gap / self.half).powi(2)).max(EDGE);
        (way.0 * speed, way.1 * speed)
    }

    pub fn half(&self) -> f32 {
        self.half
    }

    /// A place in the water, by its share of the length and its share of the way from bank to bank.
    pub fn place(&self, along: f32, across: f32) -> (f32, f32) {
        let last = self.points.len() - 2;
        let spot = along.clamp(0.0, 0.999) * (last + 1) as f32;
        let i = (spot as usize).min(last);
        let ((x0, y0), (x1, y1)) = (self.points[i], self.points[i + 1]);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let long = dx.hypot(dy).max(0.01);
        let (share, side) = (spot - i as f32, across * self.half);
        (x0 + dx * share - dy / long * side, y0 + dy * share + dx / long * side)
    }
}
