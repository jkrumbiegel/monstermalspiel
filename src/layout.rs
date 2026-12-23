use crate::game::{PAGE_WIDTH, VisibleBand};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub scale: f64,
    pub left: f64,
    pub top: f64,
    pub buttons_beside: bool,
}

pub fn place_paper(width: f64, height: f64, band: &VisibleBand, button: f64) -> Placement {
    let beside = scale_with_buttons_beside(width, height, band, button);
    let above_and_below = scale_with_buttons_above_and_below(width, height, band, button);
    let buttons_beside = beside > above_and_below;
    let scale = beside.max(above_and_below);

    let centered_top = (height - band.height() * scale) / 2.0;
    let top = if buttons_beside {
        centered_top
    } else {
        let highest = (button - band.strip_above * scale).max(0.0);
        let lowest = height - band.height() * scale - (button - band.strip_below * scale).max(0.0);
        centered_top.min(lowest).max(highest)
    };
    Placement { scale, left: (width - PAGE_WIDTH * scale) / 2.0, top, buttons_beside }
}

fn scale_with_buttons_beside(width: f64, height: f64, band: &VisibleBand, button: f64) -> f64 {
    ((width - 2.0 * button) / PAGE_WIDTH).min(height / band.height())
}

fn scale_with_buttons_above_and_below(width: f64, height: f64, band: &VisibleBand, button: f64) -> f64 {
    let part_height = band.height() - band.strip_above - band.strip_below;
    [
        width / PAGE_WIDTH,
        height / band.height(),
        (height - button) / (part_height + band.strip_above),
        (height - button) / (part_height + band.strip_below),
        (height - 2.0 * button) / part_height,
    ]
    .into_iter()
    .fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    const BUTTON: f64 = 70.0;

    #[test]
    fn paper_uses_the_full_width_when_there_is_enough_height() {
        let placement = place_paper(1180.0, 820.0, &Game::new(3).visible_band(1), BUTTON);
        assert_eq!((placement.scale, placement.left), (1180.0 / PAGE_WIDTH, 0.0));
    }

    #[test]
    fn paper_uses_the_full_height_on_a_wide_screen() {
        let band = Game::new(3).visible_band(1);
        let placement = place_paper(844.0, 390.0, &band, BUTTON);
        assert!(placement.buttons_beside);
        assert_eq!((placement.scale, placement.top), (390.0 / band.height(), 0.0));
    }

    #[test]
    fn buttons_only_ever_cover_the_folded_strips() {
        for (width, height) in [(375.0, 667.0), (844.0, 390.0), (820.0, 1180.0), (1180.0, 820.0), (900.0, 500.0)] {
            for part_count in [3, 4] {
                for part in 0..part_count {
                    let band = Game::new(part_count).visible_band(part);
                    let placement = place_paper(width, height, &band, BUTTON);
                    let part_top = placement.top + band.strip_above * placement.scale;
                    let part_bottom = placement.top + (band.height() - band.strip_below) * placement.scale;

                    let is_clear_vertically = part_top >= BUTTON - 1e-9 && part_bottom <= height - BUTTON + 1e-9;
                    let is_clear_horizontally = placement.left >= BUTTON - 1e-9;
                    assert!(is_clear_vertically || is_clear_horizontally);
                    assert!(placement.top >= -1e-9 && placement.top + band.height() * placement.scale <= height + 1e-9);
                }
            }
        }
    }
}
