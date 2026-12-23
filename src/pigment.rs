use crate::bands::{BANDS, BANDS_TO_RGB, BASE_SPECTRA};
use crate::palette::Rgb;
use crate::paper;
use std::sync::LazyLock;

const THICKNESS_STEPS: usize = 256;
const DARKEST_REFLECTANCE: f32 = 0.004;
const BRIGHTEST_REFLECTANCE: f32 = 0.985;
const SCATTERING: f32 = 0.8;
const HIDING: f32 = 1e-4;
const BRIGHTNESS_SEARCH_STEPS: usize = 14;
const ENCODING_STEPS: usize = 4096;

pub type Spectrum = [f32; BANDS];
type Linear = [f32; 3];

static TO_LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| std::array::from_fn(|value| decode(value as f32 / 255.0)));

static TO_SRGB: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let encode = |step| {
        let value = step as f32 / ENCODING_STEPS as f32;
        let encoded = if value <= 0.0031308 { value * 12.92 } else { 1.055 * value.powf(1.0 / 2.4) - 0.055 };
        (encoded * 255.0).round() as u8
    };
    (0..=ENCODING_STEPS).map(encode).collect()
});

/// A paint film, tabulated over its strength. Each step is a physical Kubelka-Munk layer. On its own such a layer drifts
/// to another hue when diluted, so over white it is corrected to a lighter version of the color. The correction fades
/// with the whiteness of the ground, which leaves the mixing of paints to the physics.
pub struct Film {
    layers: Vec<Layer>,
    corrections_over_white: Vec<Linear>,
    over_bare_paper: Vec<Rgb>,
    steps_per_thickness: f32,
}

struct Layer {
    reflected: Spectrum,
    transmitted_twice: Spectrum,
}

impl Film {
    pub fn new(color: Rgb, greatest_thickness: f32) -> Self {
        let masstone = to_spectrum(to_linear(color));
        let white = to_spectrum([1.0; 3]);
        let thickness_at = |step: usize| greatest_thickness * step as f32 / (THICKNESS_STEPS - 1) as f32;

        let film_at = |step: usize| {
            let strength = 1.0 - (-thickness_at(step)).exp();
            let target = lightened(color, strength);
            let layer = layer_as_bright_as(luminance(target), &masstone, strength);
            let change = to_rgb_weights(&layer.change_of(&white));
            let correction = std::array::from_fn(|channel| target[channel] - 1.0 - change[channel]);
            (layer, correction)
        };
        let (layers, corrections_over_white) = (0..THICKNESS_STEPS).map(film_at).unzip();
        let steps_per_thickness = (THICKNESS_STEPS - 1) as f32 / greatest_thickness;
        let mut film = Self { layers, corrections_over_white, over_bare_paper: Vec::new(), steps_per_thickness };
        film.over_bare_paper = (0..THICKNESS_STEPS).map(|step| film.mix_with(paper::COLOR, step, 1.0)).collect();
        film
    }

    #[inline]
    pub fn paint_over(&self, ground: Rgb, thickness: f32, coverage: f32) -> Rgb {
        let step = ((thickness * self.steps_per_thickness) as usize).min(THICKNESS_STEPS - 1);
        if coverage == 1.0 && ground == paper::COLOR {
            self.over_bare_paper[step]
        } else {
            self.mix_with(ground, step, coverage)
        }
    }

    #[inline]
    fn mix_with(&self, ground: Rgb, step: usize, coverage: f32) -> Rgb {
        let ground_linear = to_linear(ground);
        let whiteness = ground_linear[0].min(ground_linear[1]).min(ground_linear[2]);
        let change = to_rgb_weights(&self.layers[step].change_of(&to_spectrum(ground_linear)));
        let correction = &self.corrections_over_white[step];

        let encoded = |channel: usize| {
            let value = (ground_linear[channel] + coverage * (change[channel] + whiteness * correction[channel]))
                .clamp(0.0, 1.0);
            TO_SRGB[(value * ENCODING_STEPS as f32 + 0.5) as usize]
        };
        (encoded(0), encoded(1), encoded(2))
    }
}

impl Layer {
    fn new(masstone: &Spectrum, scattering: f32) -> Self {
        let mut layer = Self { reflected: [0.0; BANDS], transmitted_twice: [0.0; BANDS] };
        for (band, reflectance) in masstone.iter().enumerate() {
            let opaque = reflectance.clamp(DARKEST_REFLECTANCE, BRIGHTEST_REFLECTANCE);
            let a = (1.0 + opaque * opaque) / (2.0 * opaque);
            let b = (1.0 - opaque * opaque) / (2.0 * opaque);
            let depth = (b * scattering).min(40.0);
            let denominator = a * depth.sinh() + b * depth.cosh();

            layer.reflected[band] = depth.sinh() / denominator;
            layer.transmitted_twice[band] = (b / denominator).powi(2);
        }
        layer
    }

    #[inline]
    fn change_of(&self, ground: &Spectrum) -> Spectrum {
        let mut change = [0.0; BANDS];
        for band in 0..BANDS {
            let (reflected, below) = (self.reflected[band], ground[band]);
            change[band] = reflected + self.transmitted_twice[band] * below / (1.0 - reflected * below) - below;
        }
        change
    }
}

fn layer_as_bright_as(brightness: f32, masstone: &Spectrum, strength: f32) -> Layer {
    let odds = strength / (1.0 - strength).max(1e-5);
    // Over white, light paints look the same at any thickness, so their own lightness has to tell how much they cover.
    let covering_of_light_paint = SCATTERING * odds * luminance(to_rgb_weights(masstone)).powi(8);
    let mut thinnest = covering_of_light_paint.max(HIDING * odds * odds);
    let mut thickest = thinnest.max(SCATTERING * odds);
    let white = to_spectrum([1.0; 3]);
    let brightness_over_white = |layer: &Layer| 1.0 + luminance(to_rgb_weights(&layer.change_of(&white)));

    for _ in 0..BRIGHTNESS_SEARCH_STEPS {
        let middle = (thinnest + thickest) / 2.0;
        if brightness_over_white(&Layer::new(masstone, middle)) > brightness {
            thinnest = middle;
        } else {
            thickest = middle;
        }
    }
    Layer::new(masstone, thickest)
}

fn luminance([r, g, b]: Linear) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn lightened((r, g, b): Rgb, strength: f32) -> Linear {
    [r, g, b].map(|channel| decode((255.0 - strength * (255.0 - f32::from(channel))) / 255.0))
}

fn decode(value: f32) -> f32 {
    if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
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
    fn diluted_paint_over_white_is_a_lighter_version_of_itself() {
        let half_strength = 2f32.ln();
        for (color, lighter) in [(BLUE, (138, 168, 238)), (YELLOW, (253, 238, 143)), (BLACK, (128, 128, 128))] {
            let painted = Film::new(color, 1.0).paint_over(WHITE, half_strength, 1.0);
            assert!(max_difference(painted, lighter) <= 2, "{color:?} became {painted:?}");
        }
    }

    #[test]
    fn white_covers_more_the_less_it_is_diluted() {
        let over_black: Vec<u8> =
            [0.25, 0.7, 1.9, 6.0].map(|t| Film::new(WHITE, 6.0).paint_over(BLACK, t, 1.0).0).into();
        assert!(over_black.is_sorted() && over_black[0] > 40 && over_black[3] > 240, "{over_black:?}");
    }

    #[test]
    fn thin_blue_over_yellow_is_green() {
        let (r, g, b) = Film::new(BLUE, 1.0).paint_over(YELLOW, 0.8, 1.0);
        assert!(g > r + 20 && g > b + 20, "{:?}", (r, g, b));
    }
}
