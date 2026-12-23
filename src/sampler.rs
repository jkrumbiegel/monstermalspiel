use crate::game::{Point, Stroke, VisibleBand};
use crate::palette::{self, Rgb};
use crate::paper;
use crate::wet_stroke::{Area, WetStroke};
use std::cell::RefCell;

thread_local! {
    static STRIPED_SHEET: RefCell<Sheet> = RefCell::default();
}

const UNDILUTED: u8 = 0;
const STRIPE_COLORS: [Rgb; 5] = [(250, 215, 30), (225, 30, 30), (30, 180, 50), (20, 80, 225), (0, 0, 0)];
const STRIPE_WIDTH_IN_SPACINGS: f64 = 0.36;
const DAB_CENTERS_IN_RADII: [(f64, f64); 3] = [(-0.62, -0.5), (0.62, -0.5), (0.0, 0.57)];
const SWOOSH: [(f64, f64); 12] = [
    (0.0, 0.2),
    (0.1, 0.05),
    (0.27, 0.04),
    (0.25, 0.45),
    (0.17, 0.9),
    (0.33, 0.95),
    (0.5, 0.5),
    (0.62, 0.1),
    (0.74, 0.16),
    (0.66, 0.6),
    (0.68, 0.98),
    (1.0, 0.74),
];

struct Field {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

impl Field {
    fn point(&self, (x, y): (f64, f64)) -> Point {
        ((self.left + x * self.width).round() as i16, (self.top + y * self.height).round() as i16)
    }
}

#[derive(Clone, Default)]
struct Sheet {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Sheet {
    fn striped(width: usize, height: usize) -> Self {
        let mut sheet = Self { width, height, pixels: blank_pixels(width, height) };
        stripes(&fields(width as f64, height as f64).1).for_each(|stripe| sheet.paint(&stripe));
        sheet
    }

    fn paint(&mut self, stroke: &Stroke) {
        let area = Area { left: 0, top: 0, right: self.width as i32, bottom: self.height as i32 };
        let band = VisibleBand { top: 0.0, bottom: self.height as f64, strip_above: 0.0, strip_below: 0.0 };
        WetStroke::complete(stroke, area, band).paint_onto(&mut self.pixels, area);
    }
}

/// A sheet for trying out paint: three overlapping dabs, and a swoosh with the chosen pen across stripes of other colors.
pub fn trial_sheet(width: usize, height: usize, color: u8, water: u8, pen_width: u16) -> Vec<u8> {
    let (dab_field, stripe_field) = fields(width as f64, height as f64);
    let swoosh_points = SWOOSH.map(|position| stripe_field.point(position)).to_vec();
    let swoosh = Stroke { color, water, width: pen_width, points: swoosh_points };

    let mut sheet = striped_sheet(width, height);
    dabs(&dab_field, color, water).chain([swoosh]).for_each(|stroke| sheet.paint(&stroke));
    sheet.pixels
}

fn striped_sheet(width: usize, height: usize) -> Sheet {
    STRIPED_SHEET.with_borrow_mut(|sheet| {
        if (sheet.width, sheet.height) != (width, height) {
            *sheet = Sheet::striped(width, height);
        }
        sheet.clone()
    })
}

fn fields(width: f64, height: f64) -> (Field, Field) {
    if width > height {
        (
            Field { left: 0.04 * width, top: 0.0, width: 0.4 * width, height },
            Field { left: 0.52 * width, top: 0.14 * height, width: 0.4 * width, height: 0.72 * height },
        )
    } else {
        (
            Field { left: 0.0, top: 0.03 * height, width, height: 0.4 * height },
            Field { left: 0.14 * width, top: 0.52 * height, width: 0.72 * width, height: 0.38 * height },
        )
    }
}

fn blank_pixels(width: usize, height: usize) -> Vec<u8> {
    let color_at = |index| {
        let (r, g, b) = paper::color(index % width, index / width);
        [r, g, b, 255]
    };
    (0..width * height).flat_map(color_at).collect()
}

fn dabs(field: &Field, color: u8, water: u8) -> impl Iterator<Item = Stroke> {
    let radius = 0.27 * field.width.min(field.height);
    let middle = field.point((0.5, 0.5));
    DAB_CENTERS_IN_RADII.into_iter().map(move |(x, y)| {
        let center = (middle.0 + (x * radius) as i16, middle.1 + (y * radius) as i16);
        Stroke::new(color, water, (2.0 * radius) as u16, center)
    })
}

fn stripes(field: &Field) -> impl Iterator<Item = Stroke> {
    let spacing = 1.0 / STRIPE_COLORS.len() as f64;
    let width = (STRIPE_WIDTH_IN_SPACINGS * spacing * field.width) as u16;
    STRIPE_COLORS.into_iter().enumerate().map(move |(index, color)| {
        let x = spacing * (index as f64 + 0.5);
        let points = vec![field.point((x, -0.05)), field.point((x, 1.05))];
        Stroke { color: palette::nearest_color(color), water: UNDILUTED, width, points }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::COLOR_COUNT;

    const PALE_GRAY: Rgb = (200, 200, 200);
    const RED: Rgb = (225, 30, 30);

    #[test]
    fn dabs_get_darker_with_every_overlap() {
        let (width, height) = (600, 1200);
        let pixels = trial_sheet(width, height, palette::nearest_color(RED), 170, 35);
        let field = fields(width as f64, height as f64).0;
        let radius = 0.27 * field.height;
        let green_at = |x: f64, y: f64| {
            let (column, row) = field.point((0.5, 0.5));
            let (x, y) = ((f64::from(column) + x * radius) as usize, (f64::from(row) + y * radius) as usize);
            pixels[(y * width + x) * 4 + 1]
        };
        let [once, twice, thrice] = [(-0.9, -0.6), (0.0, -0.8), (0.0, -0.2)].map(|(x, y)| green_at(x, y));
        assert!(once > twice + 20 && twice > thrice + 10, "{once} {twice} {thrice}");
    }

    #[test]
    fn pale_gray_is_cloudy_but_not_grainy() {
        let area = Area { left: 0, top: 0, right: 400, bottom: 400 };
        let band = VisibleBand { top: 0.0, bottom: 400.0, strip_above: 0.0, strip_below: 0.0 };
        let pale_gray = (0..COLOR_COUNT as u8).find(|&color| palette::rgb(color) == PALE_GRAY).unwrap();
        let mut pixels = [255; 400 * 400 * 4];
        WetStroke::complete(&Stroke::new(pale_gray, 170, 380, (200, 200)), area, band).paint_onto(&mut pixels, area);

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
