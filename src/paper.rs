use crate::palette::Rgb;
use std::f32::consts::{PI, TAU};
use std::sync::LazyLock;

const TILE: usize = 512;
pub const COLOR: Rgb = (253, 252, 249);
const GRAIN_ON_PAPER: f32 = 3.25;
const GRAIN_ON_PAINT: f32 = 14.3;
const FIBERS: usize = 30_000;
const SHORTEST_FIBER: f32 = 6.0;
const LONGEST_FIBER: f32 = 18.0;
const FIBER_BEND: f32 = 0.05;
const FIBER_STEP: f32 = 0.5;

/// Felted fibers of the sheet with a hint of relief, -0.5 to 0.5.
static GRAIN: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let (felt, relief) = (normalized(felt()), normalized(relief()));
    centered(felt.iter().zip(relief).map(|(felt, relief)| felt + 0.35 * relief).collect())
});
/// Fine and medium irregularity that frays the edges of strokes, -0.5 to 0.5.
static FRAYING: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let (fine, medium) = (texture(&[(1, 1.0)], 1), texture(&[(9, 0.35), (28, 0.65)], 2));
    fine.iter().zip(medium).map(|(fine, medium)| 0.4 * fine + 0.6 * medium).collect()
});
/// Broad, smooth unevenness of how paint settles, -0.5 to 0.5. Anything finer makes the paint look grainy.
static POOLING: LazyLock<Vec<f32>> = LazyLock::new(|| texture(&[(28, 1.0)], 2));

pub fn fraying(x: usize, y: usize) -> f32 {
    FRAYING[(y % TILE) * TILE + x % TILE]
}

pub fn pooling(x: usize, y: usize) -> f32 {
    POOLING[(y % TILE) * TILE + x % TILE]
}

/// As smooth as the pooling, but taken from elsewhere on the sheet so that dark rims do not follow the clouds.
pub fn rim_variation(x: usize, y: usize) -> f32 {
    pooling(x + 211, y + 307)
}

/// Lays the grain of the sheet over a finished picture, so that it shows on paint as well as on bare paper.
pub fn add_grain(pixels: &mut [u8], left: usize, top: usize, width: usize) {
    for (row, line) in pixels.chunks_exact_mut(width * 4).enumerate() {
        let grain = &GRAIN[(top + row) % TILE * TILE..][..TILE];
        for (column, pixel) in line.chunks_exact_mut(4).enumerate() {
            let faintest = pixel[0].min(pixel[1]).min(pixel[2]);
            let paint = 1.0 - f32::from(faintest) / 255.0;
            let shade = (GRAIN_ON_PAPER + paint * (GRAIN_ON_PAINT - GRAIN_ON_PAPER)) * grain[(left + column) % TILE];
            for channel in &mut pixel[..3] {
                *channel = (f32::from(*channel) + shade + 0.5) as u8;
            }
        }
    }
}

fn texture(blurs_and_weights: &[(usize, f32)], seed: u32) -> Vec<f32> {
    let mut texture = vec![0.0; TILE * TILE];
    for &(blur, weight) in blurs_and_weights {
        let layer = normalized(blurred_noise(blur, seed + blur as u32));
        texture.iter_mut().zip(layer).for_each(|(value, addition)| *value += weight * addition);
    }
    centered(texture)
}

fn centered(values: Vec<f32>) -> Vec<f32> {
    normalized(values).iter().map(|value| (value / 5.0).clamp(-0.5, 0.5)).collect()
}

/// Short, nearly straight fibers, without the larger blotches that make paper look dirty.
fn felt() -> Vec<f32> {
    let mut sheet = vec![0.0; TILE * TILE];
    (0..FIBERS).for_each(|index| lay_fiber(&mut sheet, index));

    let fibers = softened(sheet, 0.12);
    let blotches = softened(fibers.clone(), 4.0);
    fibers.iter().zip(blotches).map(|(fiber, blotch)| fiber - blotch).collect()
}

fn lay_fiber(sheet: &mut [f32], index: usize) {
    let random = |property| hash(index, property, 4);
    let (mut x, mut y) = (random(0) * TILE as f32, random(1) * TILE as f32);
    let mut direction = random(2) * TAU;
    let length = SHORTEST_FIBER + random(3) * (LONGEST_FIBER - SHORTEST_FIBER);
    let bend = (random(4) - 0.5) * FIBER_BEND;
    let strength = (0.4 + 0.6 * random(5)) * if random(6) < 0.5 { -1.0 } else { 1.0 };

    for step in 0..(length / FIBER_STEP) as usize {
        let taper = (PI * step as f32 * FIBER_STEP / length).sin().sqrt();
        add_between_pixels(sheet, x, y, strength * taper);
        x += FIBER_STEP * direction.cos();
        y += FIBER_STEP * direction.sin();
        direction += FIBER_STEP * bend;
    }
}

fn add_between_pixels(sheet: &mut [f32], x: f32, y: f32, amount: f32) {
    let (right, below) = (x - x.floor(), y - y.floor());
    let (column, row) = (x.floor() as i32, y.floor() as i32);
    for (dx, dy, share) in [
        (0, 0, (1.0 - right) * (1.0 - below)),
        (1, 0, right * (1.0 - below)),
        (0, 1, (1.0 - right) * below),
        (1, 1, right * below),
    ] {
        let wrapped = |position: i32| position.rem_euclid(TILE as i32) as usize;
        sheet[wrapped(row + dy) * TILE + wrapped(column + dx)] += amount * share;
    }
}

/// Bumps of the sheet in light that falls from one corner.
fn relief() -> Vec<f32> {
    let heights = softened(noise(5), 0.81);
    let height = |x: usize, y: usize| heights[y % TILE * TILE + x % TILE];
    (0..TILE * TILE)
        .map(|index| (index % TILE, index / TILE))
        .map(|(x, y)| height(x, y + TILE - 1) - height(x, y + 1) + height(x + TILE - 1, y) - height(x + 1, y))
        .collect()
}

fn softened(mut values: Vec<f32>, variance: f32) -> Vec<f32> {
    let passes = (variance / 0.5).ceil();
    let spill = variance / passes / 2.0;
    for _ in 0..2 * passes as usize {
        values = soften_rows_and_transpose(&values, spill);
    }
    values
}

fn soften_rows_and_transpose(values: &[f32], spill: f32) -> Vec<f32> {
    let mut transposed = vec![0.0; values.len()];
    for (y, row) in values.chunks_exact(TILE).enumerate() {
        for x in 0..TILE {
            let neighbors = row[(x + TILE - 1) % TILE] + row[(x + 1) % TILE];
            transposed[x * TILE + y] = (1.0 - 2.0 * spill) * row[x] + spill * neighbors;
        }
    }
    transposed
}

fn normalized(values: Vec<f32>) -> Vec<f32> {
    let count = values.len() as f32;
    let mean = values.iter().sum::<f32>() / count;
    let deviation = (values.iter().map(|value| (value - mean).powi(2)).sum::<f32>() / count).sqrt();
    values.iter().map(|value| (value - mean) / deviation).collect()
}

fn blurred_noise(blur: usize, seed: u32) -> Vec<f32> {
    let mut noise = noise(seed);
    for _ in 0..3 {
        noise = blur_rows_and_transpose(&noise, blur);
        noise = blur_rows_and_transpose(&noise, blur);
    }
    noise
}

fn noise(seed: u32) -> Vec<f32> {
    (0..TILE * TILE).map(|index| hash(index % TILE, index / TILE, seed)).collect()
}

fn blur_rows_and_transpose(values: &[f32], blur: usize) -> Vec<f32> {
    let mut transposed = vec![0.0; values.len()];
    for (y, row) in values.chunks_exact(TILE).enumerate() {
        let mut sum: f32 = (0..=2 * blur).map(|offset| row[(TILE + offset - blur) % TILE]).sum();
        for x in 0..TILE {
            transposed[x * TILE + y] = sum;
            sum += row[(x + blur + 1) % TILE] - row[(TILE + x - blur) % TILE];
        }
    }
    transposed
}

fn hash(x: usize, y: usize, seed: u32) -> f32 {
    let mut state =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    state = (state ^ (state >> 15)).wrapping_mul(0x2C1B_3C6D);
    state = (state ^ (state >> 12)).wrapping_mul(0x297A_2D39);
    ((state ^ (state >> 15)) & 0xFFFF) as f32 / 65535.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grainy(color: Rgb) -> Vec<u8> {
        let mut pixels = [color.0, color.1, color.2, 255].repeat(TILE * TILE);
        add_grain(&mut pixels, 0, 0, TILE);
        pixels.chunks_exact(4).map(|pixel| pixel[0]).collect()
    }

    #[test]
    fn paper_is_almost_white_with_a_faint_texture() {
        let reds = grainy(COLOR);
        assert_eq!((reds.iter().min(), reds.iter().max()), (Some(&251), Some(&255)));
    }

    #[test]
    fn grain_shows_on_paint_too() {
        let reds = grainy((100, 100, 100));
        assert_eq!((reds.iter().min(), reds.iter().max()), (Some(&95), Some(&105)));
    }
}
