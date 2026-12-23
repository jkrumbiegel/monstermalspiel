use crate::palette::Rgb;
use std::sync::LazyLock;

const TILE: usize = 512;
const SHEET_COLOR: [f32; 3] = [253.0, 252.0, 249.0];
const GRAIN_SHADING: f32 = 4.0;

/// Barely visible speckle of the bare sheet, -0.5 to 0.5.
static GRAIN: LazyLock<Vec<f32>> = LazyLock::new(|| texture(&[(0, 0.7), (1, 0.3)], 3));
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

pub fn color(x: usize, y: usize) -> Rgb {
    let shade = GRAIN_SHADING * GRAIN[(y % TILE) * TILE + x % TILE];
    let [r, g, b] = SHEET_COLOR.map(|channel| (channel + shade).round().clamp(0.0, 255.0) as u8);
    (r, g, b)
}

fn texture(blurs_and_weights: &[(usize, f32)], seed: u32) -> Vec<f32> {
    let mut texture = vec![0.0; TILE * TILE];
    for &(blur, weight) in blurs_and_weights {
        let layer = normalized(blurred_noise(blur, seed + blur as u32));
        texture.iter_mut().zip(layer).for_each(|(value, addition)| *value += weight * addition);
    }
    normalized(texture).iter().map(|value| (value / 5.0).clamp(-0.5, 0.5)).collect()
}

fn normalized(values: Vec<f32>) -> Vec<f32> {
    let count = values.len() as f32;
    let mean = values.iter().sum::<f32>() / count;
    let deviation = (values.iter().map(|value| (value - mean).powi(2)).sum::<f32>() / count).sqrt();
    values.iter().map(|value| (value - mean) / deviation).collect()
}

fn blurred_noise(blur: usize, seed: u32) -> Vec<f32> {
    let mut noise: Vec<f32> = (0..TILE * TILE).map(|index| hash(index % TILE, index / TILE, seed)).collect();
    for _ in 0..3 {
        noise = blur_rows_and_transpose(&noise, blur);
        noise = blur_rows_and_transpose(&noise, blur);
    }
    noise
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

    #[test]
    fn paper_is_almost_white_with_a_faint_texture() {
        let reds: Vec<u8> = (0..TILE * TILE).map(|index| color(index % TILE, index / TILE).0).collect();
        assert_eq!((reds.iter().min(), reds.iter().max()), (Some(&251), Some(&255)));
    }
}
