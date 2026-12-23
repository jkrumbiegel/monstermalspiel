use crate::palette::{self, Rgb};
use crate::pigment::Film;

pub const WATER_LEVELS: usize = 4;
pub const DEFAULT_WATER: u8 = 1;

/// How a stroke settles, from hardly diluted to very wet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dilution {
    pub thickness: f32,
    pub pigment_at_rim: f32,
    pub pooling: f32,
    pub granulation: f32,
}

const DILUTIONS: [Dilution; WATER_LEVELS] = [
    Dilution { thickness: 4.0, pigment_at_rim: 0.0, pooling: 0.2, granulation: 0.2 },
    Dilution { thickness: 0.3, pigment_at_rim: 0.8, pooling: 0.9, granulation: 0.35 },
    Dilution { thickness: 0.08, pigment_at_rim: 1.1, pooling: 0.9, granulation: 0.35 },
    Dilution { thickness: 0.022, pigment_at_rim: 1.4, pooling: 0.9, granulation: 0.35 },
];

pub fn dilution(water: u8) -> Dilution {
    DILUTIONS[usize::from(water).min(WATER_LEVELS - 1)]
}

pub fn swatch(color: u8, water: u8) -> Rgb {
    let thickness = dilution(water).thickness;
    Film::new(palette::rgb(color), thickness).paint_over((255, 255, 255), thickness, 1.0)
}
