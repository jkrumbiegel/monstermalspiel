use crate::game::{Game, MAX_UNDO, PAGE_HEIGHT, PAGE_WIDTH, VisibleBand};
use crate::palette::Rgb;
use crate::paper;
use crate::wet_stroke::{Area, WetStroke};
use std::collections::VecDeque;

const CHANNELS: usize = 4;
const WIDTH: usize = PAGE_WIDTH as usize;
pub const PAGE: Area = Area { left: 0, top: 0, right: PAGE_WIDTH as i32, bottom: PAGE_HEIGHT as i32 };

/// The dried paint of the whole page, plus what is needed to take the newest strokes back off.
pub struct Painting {
    pixels: Vec<u8>,
    before_part: Patch,
    before_strokes: VecDeque<Patch>,
}

struct Patch {
    area: Area,
    pixels: Vec<u8>,
}

pub fn band_area(band: &VisibleBand) -> Area {
    Area { top: band.top as i32, bottom: band.bottom.ceil() as i32, ..PAGE }.intersection(PAGE)
}

impl Painting {
    pub fn blank() -> Self {
        let pixels = (0..WIDTH * PAGE_HEIGHT as usize)
            .flat_map(|index| opaque(paper::color(index % WIDTH, index / WIDTH)))
            .collect();
        Self { pixels, before_part: Patch { area: Area::EMPTY, pixels: Vec::new() }, before_strokes: VecDeque::new() }
    }

    pub fn of_game(game: &Game) -> Self {
        let mut painting = Self::blank();
        for (part, strokes) in game.parts().iter().enumerate().take(game.current() + 1) {
            let band = game.visible_band(part);
            painting.begin_part(&band);
            for stroke in strokes {
                painting.dry(&WetStroke::complete(stroke, band_area(&band), band));
            }
        }
        painting
    }

    pub fn begin_part(&mut self, band: &VisibleBand) {
        self.before_part = self.patch(band_area(band));
        self.before_strokes.clear();
    }

    pub fn clear_part(&mut self) {
        let before_part = std::mem::replace(&mut self.before_part, Patch { area: Area::EMPTY, pixels: Vec::new() });
        self.restore(&before_part);
        self.before_part = before_part;
        self.before_strokes.clear();
    }

    pub fn dry(&mut self, stroke: &WetStroke) {
        let area = stroke.painted_area();
        self.before_strokes.push_back(self.patch(area));
        if self.before_strokes.len() > MAX_UNDO {
            self.before_strokes.pop_front();
        }

        let painted = Patch { area, pixels: self.view(area, &[stroke]) };
        self.restore(&painted);
    }

    pub fn undo(&mut self) -> Area {
        let Some(before) = self.before_strokes.pop_back() else { return Area::EMPTY };
        self.restore(&before);
        before.area
    }

    pub fn view(&self, area: Area, wet_strokes: &[&WetStroke]) -> Vec<u8> {
        let mut pixels = self.patch(area).pixels;
        for stroke in wet_strokes {
            let wet_area = stroke.painted_area().intersection(area);
            for y in wet_area.top..wet_area.bottom {
                let row = (y - area.top) as usize * area.width();
                for x in wet_area.left..wet_area.right {
                    let start = (row + (x - area.left) as usize) * CHANNELS;
                    let pixel = &mut pixels[start..start + CHANNELS];
                    let painted = stroke.paint_over((pixel[0], pixel[1], pixel[2]), x, y);
                    pixel.copy_from_slice(&opaque(painted));
                }
            }
        }
        pixels
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    fn patch(&self, area: Area) -> Patch {
        let rows = (area.top..area.bottom).flat_map(|y| &self.pixels[row_range(area, y)]);
        let mut pixels = Vec::with_capacity(area.width() * area.height() * CHANNELS);
        pixels.extend(rows);
        Patch { area, pixels }
    }

    fn restore(&mut self, patch: &Patch) {
        if patch.area.is_empty() {
            return;
        }
        let rows = patch.pixels.chunks_exact(patch.area.width() * CHANNELS);
        for (y, row) in (patch.area.top..patch.area.bottom).zip(rows) {
            self.pixels[row_range(patch.area, y)].copy_from_slice(row);
        }
    }
}

fn row_range(area: Area, y: i32) -> std::ops::Range<usize> {
    let start = (y as usize * WIDTH + area.left as usize) * CHANNELS;
    start..start + area.width() * CHANNELS
}

fn opaque((r, g, b): Rgb) -> [u8; CHANNELS] {
    [r, g, b, 255]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stroke;

    const INK_COLOR: u8 = 71;

    fn stroke(color: u8, water: u8, points: Vec<(i16, i16)>) -> Stroke {
        Stroke { color, water, width: 100, points }
    }

    fn game_with(strokes: Vec<Stroke>) -> Game {
        let mut game = Game::new(3);
        strokes.into_iter().for_each(|stroke| game.add(stroke));
        game
    }

    fn pixel(painting: &Painting, x: usize, y: usize) -> [u8; 3] {
        let start = (y * WIDTH + x) * CHANNELS;
        painting.pixels()[start..start + 3].try_into().unwrap()
    }

    #[test]
    fn crossing_itself_does_not_add_paint_but_a_second_stroke_does() {
        let across = vec![(200, 500), (600, 500)];
        let there_and_back = vec![(200, 500), (600, 500), (200, 500), (600, 500)];
        let once = Painting::of_game(&game_with(vec![stroke(INK_COLOR, 2, across.clone())]));
        let retraced = Painting::of_game(&game_with(vec![stroke(INK_COLOR, 2, there_and_back)]));
        let twice =
            Painting::of_game(&game_with(vec![stroke(INK_COLOR, 2, across.clone()), stroke(INK_COLOR, 2, across)]));

        let brightness = |painting: &Painting| pixel(painting, 400, 500).map(u32::from).iter().sum::<u32>();
        assert_eq!(pixel(&once, 400, 500), pixel(&retraced, 400, 500));
        assert!(brightness(&twice) + 10 < brightness(&once), "{} {}", brightness(&twice), brightness(&once));
    }

    #[test]
    fn a_stroke_drawn_live_equals_the_restored_one() {
        let zigzag = stroke(INK_COLOR, 2, vec![(200, 500), (300, 300), (420, 600), (500, 480)]);
        let game = game_with(vec![zigzag.clone()]);
        let band = game.visible_band(0);

        let mut live = WetStroke::new(&zigzag, band_area(&band), band);
        live.start(&zigzag);
        (2..=4).for_each(|end| drop(live.follow(&zigzag.points[..end])));
        live.finish(&zigzag);
        let mut painting = Painting::blank();
        painting.dry(&live);

        assert!(painting.pixels == Painting::of_game(&game).pixels);
    }

    #[test]
    fn undo_and_clear_bring_back_the_exact_pixels() {
        let mut game = game_with(vec![stroke(INK_COLOR, 1, vec![(200, 500), (600, 500)])]);
        let before = Painting::of_game(&game).pixels;
        game.add(stroke(40, 2, vec![(400, 300), (400, 700)]));
        let mut painting = Painting::of_game(&game);
        assert!(painting.pixels != before);

        painting.undo();
        assert!(painting.pixels == before);
        painting.clear_part();
        assert!(painting.pixels == Painting::blank().pixels);
    }

    #[test]
    fn paint_never_leaves_the_visible_band() {
        let mut game = game_with(vec![stroke(1, 0, vec![(400, 900), (400, 1500)])]);
        game.fold();
        let painting = Painting::of_game(&game);
        let blank = Painting::blank();
        assert!(pixel(&painting, 400, 1000) != pixel(&blank, 400, 1000));
        assert_eq!(pixel(&painting, 400, 1110), pixel(&blank, 400, 1110));
    }
}
