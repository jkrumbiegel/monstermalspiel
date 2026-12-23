use std::f64::consts::PI;

pub const COLOR_COUNT: usize = 100;
pub const DEFAULT_COLOR: u8 = 28;

const NEUTRALS: [Rgb; 5] = [(255, 255, 255), (0, 0, 0), (200, 200, 200), (90, 90, 90), (145, 145, 145)];
const LEMON_YELLOW: (usize, Rgb) = (48, (255, 238, 0));
const SUN_YELLOW: (usize, Rgb) = (40, (255, 224, 0));
const HEAD_RADIUS_IN_SPACINGS: f64 = 10.8;
const SEED_RADIUS_IN_SPACINGS: f64 = 0.77;

// Painter's wheel (red, yellow, green, blue evenly spread) to HSL hue: plain HSL is mostly green.
const PAINTER_HUES: [(f64, f64); 7] =
    [(0.0, 0.0), (60.0, 28.0), (120.0, 54.0), (180.0, 125.0), (240.0, 215.0), (300.0, 280.0), (360.0, 360.0)];

pub type Rgb = (u8, u8, u8);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seed {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

pub fn seed(index: usize, flower_size: f64) -> Seed {
    let spacing = flower_size / 2.0 / HEAD_RADIUS_IN_SPACINGS;
    let distance = spacing * (index as f64 + 0.5).sqrt();
    let angle = seed_angle(index).to_radians();

    Seed {
        x: flower_size / 2.0 + distance * angle.cos(),
        y: flower_size / 2.0 + distance * angle.sin(),
        radius: spacing * SEED_RADIUS_IN_SPACINGS,
    }
}

pub fn nearest_seed(x: f64, y: f64, flower_size: f64) -> Option<u8> {
    let distance_to = |index: usize| {
        let seed = seed(index, flower_size);
        (seed.x - x).hypot(seed.y - y)
    };
    let nearest = (0..COLOR_COUNT).min_by(|&a, &b| distance_to(a).total_cmp(&distance_to(b)))?;
    let reach = 2.0 * seed(nearest, flower_size).radius;
    (distance_to(nearest) <= reach).then_some(nearest as u8)
}

pub fn rgb(index: u8) -> Rgb {
    let index = usize::from(index);
    if let Some(&neutral) = NEUTRALS.get(index) {
        return neutral;
    }

    if let Some((_, yellow)) = [LEMON_YELLOW, SUN_YELLOW].into_iter().find(|&(seed, _)| seed == index) {
        return yellow;
    }

    let outwardness = (index - NEUTRALS.len()) as f64 / (COLOR_COUNT - 1 - NEUTRALS.len()) as f64;
    let lightness = 0.84 - 0.62 * outwardness;
    let hue = painter_hue(seed_angle(index));
    let glare = glare_of_green(hue);
    hsl_to_rgb(hue, 0.92 - 0.3 * glare, lightness - 0.07 * glare)
}

pub fn nearest_color((r, g, b): Rgb) -> u8 {
    let squared_distance_to = |color: &u8| {
        let (red, green, blue) = rgb(*color);
        [(r, red), (g, green), (b, blue)].map(|(a, b)| u32::from(a.abs_diff(b)).pow(2)).iter().sum::<u32>()
    };
    (0..COLOR_COUNT as u8).min_by_key(squared_distance_to).unwrap()
}

pub fn css((r, g, b): Rgb) -> String {
    format!("rgb({r},{g},{b})")
}

fn seed_angle(index: usize) -> f64 {
    let golden_angle = 180.0 * (3.0 - 5f64.sqrt());
    (index as f64 * golden_angle) % 360.0
}

fn painter_hue(angle: f64) -> f64 {
    let segment = PAINTER_HUES.windows(2).find(|pair| angle <= pair[1].0).unwrap_or(&PAINTER_HUES[5..]);
    let ((from_angle, from_hue), (to_angle, to_hue)) = (segment[0], segment[1]);
    from_hue + (angle - from_angle) / (to_angle - from_angle) * (to_hue - from_hue)
}

/// Screens show pure green far more glaringly than any other hue. Strongest at 1, and 0 for hues that are not green.
fn glare_of_green(hue: f64) -> f64 {
    (1.0 - ((hue - 120.0) / 50.0).powi(2)).max(0.0)
}

fn hsl_to_rgb(hue: f64, saturation: f64, lightness: f64) -> Rgb {
    let amplitude = saturation * lightness.min(1.0 - lightness);
    let channel = |offset: f64| {
        let k = (offset + hue / 30.0) % 12.0;
        let value = lightness - amplitude * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (value * 255.0).round() as u8
    };
    (channel(0.0), channel(8.0), channel(4.0))
}

pub const FULL_CIRCLE: f64 = 2.0 * PI;

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_hundred_colors_are_distinct() {
        let colors: HashSet<_> = (0..COLOR_COUNT as u8).map(rgb).collect();
        assert_eq!(colors.len(), 100);
    }

    #[test]
    fn hsl_conversion_matches_known_colors() {
        assert_eq!(hsl_to_rgb(0.0, 1.0, 0.5), (255, 0, 0));
        assert_eq!(hsl_to_rgb(60.0, 1.0, 0.5), (255, 255, 0));
        assert_eq!(hsl_to_rgb(240.0, 1.0, 0.25), (0, 0, 128));
    }

    #[test]
    fn touching_a_seed_selects_it() {
        for index in 0..COLOR_COUNT {
            let seed = seed(index, 300.0);
            assert_eq!(nearest_seed(seed.x, seed.y, 300.0), Some(index as u8));
        }
    }

    #[test]
    fn touching_outside_the_flower_selects_nothing() {
        assert_eq!(nearest_seed(0.0, 0.0, 300.0), None);
    }

    #[test]
    fn seeds_do_not_overlap_and_stay_inside() {
        let seeds: Vec<_> = (0..COLOR_COUNT).map(|index| seed(index, 300.0)).collect();
        for (i, a) in seeds.iter().enumerate() {
            assert!(a.x - a.radius >= 0.0 && a.x + a.radius <= 300.0);
            assert!(a.y - a.radius >= 0.0 && a.y + a.radius <= 300.0);
            for b in &seeds[..i] {
                assert!((a.x - b.x).hypot(a.y - b.y) >= 2.0 * a.radius);
            }
        }
    }
}
