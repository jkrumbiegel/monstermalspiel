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
    pub granulation: f32,
}

impl Dilution {
    fn greatest_thickness(&self) -> f32 {
        self.thickness * (1.0 + self.pigment_at_rim) * 2.0
    }
}

thread_local! {
    static FILMS: RefCell<HashMap<(u8, u8), Rc<Film>>> = RefCell::default();
}

const DILUTIONS: [Dilution; WATER_LEVELS] = [
    Dilution { thickness: 6.0, pigment_at_rim: 0.0, pooling: 0.2, granulation: 0.2 },
    Dilution { thickness: 1.9, pigment_at_rim: 0.8, pooling: 0.9, granulation: 0.35 },
    Dilution { thickness: 0.7, pigment_at_rim: 1.1, pooling: 0.9, granulation: 0.35 },
    Dilution { thickness: 0.25, pigment_at_rim: 1.4, pooling: 0.9, granulation: 0.35 },
];

pub fn dilution(water: u8) -> Dilution {
    DILUTIONS[usize::from(water).min(WATER_LEVELS - 1)]
}

pub fn film(color: u8, water: u8) -> Rc<Film> {
    let mix = || Rc::new(Film::new(palette::rgb(color), dilution(water).greatest_thickness()));
    FILMS.with_borrow_mut(|films| films.entry((color, water)).or_insert_with(mix).clone())
}

pub fn swatch(color: u8, water: u8) -> Rgb {
    film(color, water).paint_over((255, 255, 255), dilution(water).thickness, 1.0)
}
