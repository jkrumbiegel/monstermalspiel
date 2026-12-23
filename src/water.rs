use crate::palette::{self, Rgb};
use crate::pigment::Film;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const DEFAULT_WATER: u8 = 72;

const LOWEST_SURFACE: f64 = 0.1;
const HIGHEST_SURFACE: f64 = 0.9;
const MOST_FILMS_KEPT: usize = 128;

/// How a stroke settles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dilution {
    pub thickness: f32,
    pub pigment_at_rim: f32,
    pub pooling: f32,
}

impl Dilution {
    fn greatest_thickness(&self) -> f32 {
        self.thickness * (1.0 + self.pigment_at_rim) * 3.0
    }
}

const LEAST_UNEVENNESS: f32 = 0.78;

thread_local! {
    static FILMS: RefCell<HashMap<(u8, u8), Rc<Film>>> = RefCell::default();
}

/// Evenly spread from no water (0) to the most water (255).
const DILUTIONS: [Dilution; 4] = [
    Dilution { thickness: 6.0, pigment_at_rim: 0.0, pooling: 0.2 },
    Dilution { thickness: 1.9, pigment_at_rim: 0.16, pooling: 0.9 },
    Dilution { thickness: 0.7, pigment_at_rim: 0.22, pooling: 0.9 },
    Dilution { thickness: 0.25, pigment_at_rim: 0.28, pooling: 0.9 },
];

pub fn dilution(water: u8) -> Dilution {
    let position = f32::from(water) / 255.0 * (DILUTIONS.len() - 1) as f32;
    let index = (position as usize).min(DILUTIONS.len() - 2);
    let (drier, wetter, progress) = (DILUTIONS[index], DILUTIONS[index + 1], position - index as f32);
    let blend = |from: f32, to: f32| from + progress * (to - from);

    Dilution {
        thickness: drier.thickness * (wetter.thickness / drier.thickness).powf(progress),
        pigment_at_rim: blend(drier.pigment_at_rim, wetter.pigment_at_rim),
        pooling: blend(drier.pooling, wetter.pooling),
    }
}

/// The water that fills the glass up to a height, from 0 at the bottom to 1 at the brim.
pub fn filled_to(height: f64) -> u8 {
    ((height - LOWEST_SURFACE) / (HIGHEST_SURFACE - LOWEST_SURFACE) * 255.0).round() as u8
}

pub fn surface_height(water: u8) -> f64 {
    LOWEST_SURFACE + f64::from(water) / 255.0 * (HIGHEST_SURFACE - LOWEST_SURFACE)
}

pub fn film(color: u8, water: u8) -> Rc<Film> {
    let mix = || Rc::new(Film::new(palette::rgb(color), dilution(water).greatest_thickness()));
    FILMS.with_borrow_mut(|films| {
        if films.len() >= MOST_FILMS_KEPT && !films.contains_key(&(color, water)) {
            films.clear();
        }
        films.entry((color, water)).or_insert_with(mix).clone()
    })
}

/// How strongly paint gathers in soft clouds. Pale paint needs more of it, because it hardly differs from the paper.
/// White is only ever seen on top of other colors, where it already stands out.
pub fn unevenness(color: u8) -> f32 {
    let (r, g, b) = palette::rgb(color);
    match r.min(g).min(b) {
        255 => LEAST_UNEVENNESS,
        faintest_channel => LEAST_UNEVENNESS + 1.02 * f32::from(faintest_channel) / 255.0,
    }
}

pub fn swatch(color: u8, water: u8) -> Rgb {
    film(color, water).paint_over((255, 255, 255), dilution(water).thickness, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_surface_follows_the_finger_within_the_glass() {
        assert_eq!([-0.2, 0.1, 0.5, 0.9, 1.3].map(filled_to), [0, 0, 128, 255, 255]);
        for water in 0..=255 {
            assert_eq!(filled_to(surface_height(water)), water);
        }
    }

    #[test]
    fn every_bit_of_water_thins_the_paint() {
        let thicknesses: Vec<f32> = (0..=255).map(|water| dilution(water).thickness).collect();
        assert!(thicknesses.is_sorted_by(|drier, wetter| drier > wetter));
        assert_eq!((thicknesses[0], thicknesses[255]), (6.0, 0.25));
    }
}
