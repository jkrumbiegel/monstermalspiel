use crate::bands::{BANDS, BANDS_TO_RGB, BASE_SPECTRA};
use crate::palette::Rgb;
use std::sync::LazyLock;

const THICKNESS_STEPS: usize = 512;
const DARKEST_REFLECTANCE: f32 = 0.012;
const BRIGHTEST_REFLECTANCE: f32 = 0.985;
const ENCODING_STEPS: usize = 4096;

pub type Spectrum = [f32; BANDS];
type Linear = [f32; 3];

static TO_LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|value| {
        let value = value as f32 / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    })
});

static TO_SRGB: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let encode = |step| {
        let value = step as f32 / ENCODING_STEPS as f32;
        let encoded = if value <= 0.0031308 { value * 12.92 } else { 1.055 * value.powf(1.0 / 2.4) - 0.055 };
        (encoded * 255.0).round() as u8
    };
    (0..=ENCODING_STEPS).map(encode).collect()
});

/// A paint film on its own, tabulated over its thickness: what it reflects over black and what passes through twice.
pub struct Film {
    reflected: Vec<Spectrum>,
    transmitted_twice: Vec<Spectrum>,
    steps_per_thickness: f32,
}

impl Film {
    pub fn new(color: Rgb, greatest_thickness: f32) -> Self {
        let masstone = to_spectrum(to_linear(color));
        let thickness_at = |step: usize| greatest_thickness * step as f32 / (THICKNESS_STEPS - 1) as f32;
        let (reflected, transmitted_twice) =
            (0..THICKNESS_STEPS).map(|step| kubelka_munk_layer(&masstone, thickness_at(step))).unzip();

        Self { reflected, transmitted_twice, steps_per_thickness: (THICKNESS_STEPS - 1) as f32 / greatest_thickness }
    }

    #[inline]
    pub fn paint_over(&self, ground: Rgb, thickness: f32, coverage: f32) -> Rgb {
        let step = ((thickness * self.steps_per_thickness) as usize).min(THICKNESS_STEPS - 1);
        let (reflected, transmitted) = (&self.reflected[step], &self.transmitted_twice[step]);
        let ground_linear = to_linear(ground);
        let ground_spectrum = to_spectrum(ground_linear);

        let mut change: Spectrum = [0.0; BANDS];
        for band in 0..BANDS {
            let below = ground_spectrum[band];
            let painted = reflected[band] + transmitted[band] * below / (1.0 - reflected[band] * below);
            change[band] = (painted - below) * coverage;
        }

        let change = to_rgb_weights(&change);
        let encoded = |channel: usize| {
            let value = (ground_linear[channel] + change[channel]).clamp(0.0, 1.0);
            TO_SRGB[(value * ENCODING_STEPS as f32 + 0.5) as usize]
        };
        (encoded(0), encoded(1), encoded(2))
    }
}

fn kubelka_munk_layer(masstone: &Spectrum, thickness: f32) -> (Spectrum, Spectrum) {
    let mut reflected = [0.0; BANDS];
    let mut transmitted_twice = [0.0; BANDS];
    for band in 0..BANDS {
        let opaque = masstone[band].clamp(DARKEST_REFLECTANCE, BRIGHTEST_REFLECTANCE);
        let absorption_per_scattering = (1.0 - opaque).powi(2) / (2.0 * opaque);
        let a = 1.0 + absorption_per_scattering;
        let b = (a * a - 1.0).sqrt();
        let (sinh, cosh) = ((b * thickness).min(40.0).sinh(), (b * thickness).min(40.0).cosh());
        let denominator = a * sinh + b * cosh;

        reflected[band] = sinh / denominator;
        transmitted_twice[band] = (b / denominator).powi(2);
    }
    (reflected, transmitted_twice)
}

#[inline]
fn to_linear((r, g, b): Rgb) -> Linear {
    [TO_LINEAR[r as usize], TO_LINEAR[g as usize], TO_LINEAR[b as usize]]
}

#[inline]
fn to_spectrum([r, g, b]: Linear) -> Spectrum {
    let white = r.min(g).min(b);
    let (r, g, b) = (r - white, g - white, b - white);
    let (cyan, magenta, yellow) = (g.min(b), r.min(b), r.min(g));
    let weights =
        [white, cyan, magenta, yellow, (r - g.max(b)).max(0.0), (g - r.max(b)).max(0.0), (b - r.max(g)).max(0.0)];

    let mut spectrum = [0.0; BANDS];
    for (weight, base) in weights.iter().zip(&BASE_SPECTRA) {
        for band in 0..BANDS {
            spectrum[band] += weight * base[band];
        }
    }
    spectrum
}

#[inline]
fn to_rgb_weights(spectrum: &Spectrum) -> Linear {
    let mut rgb = [0.0; 3];
    for (channel, weights) in rgb.iter_mut().zip(&BANDS_TO_RGB) {
        for band in 0..BANDS {
            *channel += weights[band] * spectrum[band];
        }
    }
    rgb
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: Rgb = (255, 255, 255);
    const BLACK: Rgb = (0, 0, 0);
    const BLUE: Rgb = (20, 80, 220);
    const YELLOW: Rgb = (250, 220, 30);

    fn max_difference(a: Rgb, b: Rgb) -> u8 {
        a.0.abs_diff(b.0).max(a.1.abs_diff(b.1)).max(a.2.abs_diff(b.2))
    }

    #[test]
    fn a_film_without_thickness_changes_nothing() {
        for ground in [WHITE, BLACK, BLUE, YELLOW, (13, 200, 77)] {
            assert_eq!(Film::new(BLUE, 1.0).paint_over(ground, 0.0, 1.0), ground);
        }
    }

    #[test]
    fn a_thick_film_hides_the_ground() {
        for color in [WHITE, BLACK, BLUE, YELLOW] {
            let film = Film::new(color, 100.0);
            for ground in [WHITE, BLACK] {
                assert!(max_difference(film.paint_over(ground, 100.0, 1.0), color) <= 45, "{color:?} on {ground:?}");
            }
        }
    }

    #[test]
    fn thin_blue_over_yellow_is_green() {
        let (r, g, b) = Film::new(BLUE, 1.0).paint_over(YELLOW, 0.12, 1.0);
        assert!(g > r + 20 && g > b + 20, "{:?}", (r, g, b));
    }
}
