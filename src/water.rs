use crate::palette::{self, Rgb};
use crate::pigment::Film;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const WATER_LEVELS: usize = 4;
pub const DEFAULT_WATER: u8 = 2;

/// How a stroke settles, from hardly diluted to very wet.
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

const DILUTIONS: [Dilution; WATER_LEVELS] = [
    Dilution { thickness: 6.0, pigment_at_rim: 0.0, pooling: 0.2 },
    Dilution { thickness: 1.9, pigment_at_rim: 0.8, pooling: 0.9 },
    Dilution { thickness: 0.7, pigment_at_rim: 1.1, pooling: 0.9 },
    Dilution { thickness: 0.25, pigment_at_rim: 1.4, pooling: 0.9 },
];

pub fn dilution(water: u8) -> Dilution {
    DILUTIONS[usize::from(water).min(WATER_LEVELS - 1)]
}

/// The water level at a height in the glass, from 0 at the bottom to 1 at the brim.
pub fn level_at(height: f64) -> u8 {
    (height * WATER_LEVELS as f64).floor().clamp(0.0, (WATER_LEVELS - 1) as f64) as u8
}

pub fn film(color: u8, water: u8) -> Rc<Film> {
    let mix = || Rc::new(Film::new(palette::rgb(color), dilution(water).greatest_thickness()));
    FILMS.with_borrow_mut(|films| films.entry((color, water)).or_insert_with(mix).clone())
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
    fn touching_the_glass_higher_up_fills_in_more_water() {
        assert_eq!([-0.2, 0.1, 0.3, 0.6, 0.9, 1.3].map(level_at), [0, 0, 1, 2, 3, 3]);
    }
}
