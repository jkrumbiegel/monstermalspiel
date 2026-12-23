use crate::game::{Stroke, VisibleBand};
use crate::palette::{self, COLOR_COUNT};
use crate::paper;
use crate::wet_stroke::{Area, WetStroke};

const DAB_SIZE: f64 = 0.94;
const SECOND_DAB_SIZE: f64 = 0.6;
const SECOND_DAB_OFFSET: f64 = 0.3;

/// Every color of the flower as it looks when painted: one dab with a smaller second one on top.
pub fn painted_flower(size: usize, water: u8) -> Vec<u8> {
    let area = Area { left: 0, top: 0, right: size as i32, bottom: size as i32 };
    let mut pixels: Vec<u8> = (0..size * size)
        .flat_map(|index| {
            let (r, g, b) = paper::color(index % size, index / size);
            [r, g, b, 255]
        })
        .collect();

    for color in 0..COLOR_COUNT as u8 {
        for (relative_size, offset) in [(DAB_SIZE, 0.0), (SECOND_DAB_SIZE, SECOND_DAB_OFFSET)] {
            dab(color, water, size, relative_size, offset, area).paint_onto(&mut pixels, area);
        }
    }
    pixels
}

fn dab(color: u8, water: u8, flower_size: usize, relative_size: f64, offset: f64, area: Area) -> WetStroke {
    let seed = palette::seed(usize::from(color), flower_size as f64);
    let center = |position: f64| (position + offset * seed.radius).round() as i16;
    let width = (2.0 * seed.radius * relative_size).round() as u16;
    let stroke = Stroke::new(color, water, width, (center(seed.x), center(seed.y)));
    let band = VisibleBand { top: 0.0, bottom: flower_size as f64, strip_above: 0.0, strip_below: 0.0 };
    WetStroke::complete(&stroke, area, band)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: usize = 600;
    const PALE_GRAY: palette::Rgb = (200, 200, 200);

    fn brightness_at(pixels: &[u8], color: u8, offset: f64) -> u32 {
        let seed = palette::seed(usize::from(color), SIZE as f64);
        let position = |center: f64| (center + offset * seed.radius) as usize;
        let start = (position(seed.y) * SIZE + position(seed.x)) * 4;
        pixels[start..start + 3].iter().copied().map(u32::from).sum()
    }

    #[test]
    fn seeds_show_painting_over_and_get_lighter_with_water() {
        let [strong, watery] = [1, 3].map(|water| painted_flower(SIZE, water));
        for color in [30, 50, 70, 90] {
            assert!(brightness_at(&watery, color, 0.3) + 5 < brightness_at(&watery, color, -0.45), "{color}");
            assert!(brightness_at(&strong, color, -0.45) + 50 < brightness_at(&watery, color, -0.45), "{color}");
        }
    }

    #[test]
    fn pale_gray_is_cloudy_but_not_grainy() {
        let area = Area { left: 0, top: 0, right: 400, bottom: 400 };
        let band = VisibleBand { top: 0.0, bottom: 400.0, strip_above: 0.0, strip_below: 0.0 };
        let pale_gray = (0..COLOR_COUNT as u8).find(|&color| palette::rgb(color) == PALE_GRAY).unwrap();
        let mut pixels = [255; 400 * 400 * 4];
        WetStroke::complete(&Stroke::new(pale_gray, 2, 380, (200, 200)), area, band).paint_onto(&mut pixels, area);

        let gray_at = |x: usize, y: usize| pixels[(y * 400 + x) * 4];
        let middle = || (100..300).flat_map(|y| (100..300).map(move |x| (x, y)));

        let mut grays: Vec<u8> = middle().map(|(x, y)| gray_at(x, y)).collect();
        grays.sort_unstable();
        let (dark, light) = (grays[grays.len() / 20], grays[grays.len() * 19 / 20]);
        assert!(light - dark >= 14, "{dark} to {light}");

        let graininess = middle().map(|(x, y)| gray_at(x, y).abs_diff(gray_at(x + 1, y))).max();
        assert_eq!(graininess, Some(1));
    }
}
