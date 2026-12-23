pub const PEN_COUNT: usize = 7;

const THINNEST: f64 = 20.0;
const THICKEST: f64 = 170.0;

pub fn width(pen: usize) -> u16 {
    let progress = pen as f64 / (PEN_COUNT - 1) as f64;
    (THINNEST * (THICKEST / THINNEST).powf(progress)).round() as u16
}

pub fn relative_width(pen: usize) -> f64 {
    f64::from(width(pen)) / THICKEST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_grow_by_a_constant_factor() {
        let widths: Vec<_> = (0..PEN_COUNT).map(width).collect();
        assert_eq!(widths, [20, 29, 41, 58, 83, 119, 170]);
    }
}
