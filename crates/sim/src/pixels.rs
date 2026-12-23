//! Drawing into raw pictures with four bytes per pixel, for things that change shape while you work on them.

pub type Tone = [u8; 3];

pub struct Picture<'a> {
    data: &'a mut [u8],
    width: usize,
}

impl<'a> Picture<'a> {
    pub fn cleared(data: &'a mut [u8], width: usize) -> Self {
        data.fill(0);
        Self::over(data, width)
    }

    pub fn over(data: &'a mut [u8], width: usize) -> Self {
        Self { data, width }
    }

    pub fn put(&mut self, x: i32, y: i32, tone: Tone) {
        self.blend(x, y, tone, 255);
    }

    pub fn blend(&mut self, x: i32, y: i32, [r, g, b]: Tone, alpha: u8) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.data.len() / 4 / self.width {
            self.data[(y as usize * self.width + x as usize) * 4..][..4].copy_from_slice(&[r, g, b, alpha]);
        }
    }
}

pub const fn tone(hex: u32) -> Tone {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
}

const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];

/// Dithered steps through a row of colours for values from 0 to 1.
pub fn dither(tones: &[Tone], value: f32, x: i32, y: i32) -> Tone {
    let threshold = (BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] + 0.5) / 16.0;
    let step = value.clamp(0.0, 0.98) * (tones.len() - 1) as f32 + threshold;
    tones[(step as usize).min(tones.len() - 1)]
}

fn scattered(x: i32, y: i32) -> f32 {
    let mixed = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    (mixed ^ (mixed >> 16)) as f32 / u32::MAX as f32
}

/// Soft hills between 0 and 1 that are about one unit wide.
pub fn noise(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - left), ease(y - top));
    let at = |dx, dy| scattered(left as i32 + dx, top as i32 + dy);
    let row = |dy| at(0, dy) * (1.0 - u) + at(1, dy) * u;
    row(0) * (1.0 - v) + row(1) * v
}

pub fn blend(a: Tone, b: Tone, t: f32) -> Tone {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t.clamp(0.0, 1.0)) as u8)
}
