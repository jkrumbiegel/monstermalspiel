use crate::game::{PAGE_WIDTH, VisibleBand};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub scale: f64,
    pub left: f64,
    pub top: f64,
}

pub fn place_paper(width: f64, height: f64, toolbar_height: f64, band: &VisibleBand) -> Placement {
    let scale = (width / PAGE_WIDTH).min((height - toolbar_height) / band.height());
    let centered_top = (height - band.height() * scale) / 2.0;

    Placement { scale, left: (width - PAGE_WIDTH * scale) / 2.0, top: centered_top.max(toolbar_height) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    #[test]
    fn paper_uses_the_full_width_when_there_is_enough_height() {
        let placement = place_paper(820.0, 1180.0, 80.0, &Game::new(3).visible_band(1));
        let scale = 820.0 / PAGE_WIDTH;
        assert_eq!(placement, Placement { scale, left: 0.0, top: (1180.0 - 1230.0 * scale) / 2.0 });
    }

    #[test]
    fn paper_uses_all_height_below_the_toolbar_on_a_wide_screen() {
        let placement = place_paper(844.0, 390.0, 72.0, &Game::new(3).visible_band(1));
        let scale = 318.0 / 1230.0;
        assert_eq!(placement, Placement { scale, left: (844.0 - PAGE_WIDTH * scale) / 2.0, top: 72.0 });
    }
}
