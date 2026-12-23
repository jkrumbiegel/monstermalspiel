pub const PEN_COUNT: usize = 7;

const THINNEST: f64 = 20.0;
const THICKEST: f64 = 170.0;

pub fn width(pen: usize) -> u16 {
    let (smallest_area, largest_area) = (THINNEST.powi(2), THICKEST.powi(2));
    let step = (largest_area - smallest_area) / (PEN_COUNT - 1) as f64;
    (smallest_area + pen as f64 * step).sqrt().round() as u16
}

pub fn relative_width(pen: usize) -> f64 {
    f64::from(width(pen)) / THICKEST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_grow_linearly_in_area() {
        let widths: Vec<_> = (0..PEN_COUNT).map(width).collect();
        assert_eq!(widths, [20, 72, 99, 121, 139, 155, 170]);
    }
}
