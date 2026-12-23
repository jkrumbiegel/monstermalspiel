pub const PAGE_WIDTH: f64 = 2100.0;
pub const PAGE_HEIGHT: f64 = 2970.0;
pub const FOLD_STRIP: f64 = 120.0;
/// A plain sheet, or one that is folded for a monster of three or four parts.
pub const PART_COUNTS: [usize; 3] = [1, 3, 4];
pub const MAX_UNDO: usize = 10;

const MIN_POINT_DISTANCE: i32 = 3;

pub type Point = (i16, i16);

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub color: u8,
    pub water: u8,
    pub width: u16,
    pub points: Vec<Point>,
}

impl Stroke {
    pub fn new(color: u8, water: u8, width: u16, start: Point) -> Self {
        Self { color, water, width, points: vec![start] }
    }

    pub fn extend_to(&mut self, point: Point) -> bool {
        let last = self.points[self.points.len() - 1];
        let dx = i32::from(point.0) - i32::from(last.0);
        let dy = i32::from(point.1) - i32::from(last.1);
        let is_far_enough = dx * dx + dy * dy >= MIN_POINT_DISTANCE * MIN_POINT_DISTANCE;

        if is_far_enough {
            self.points.push(point);
        }
        is_far_enough
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisibleBand {
    pub top: f64,
    pub bottom: f64,
    pub strip_above: f64,
    pub strip_below: f64,
}

impl VisibleBand {
    pub fn height(&self) -> f64 {
        self.bottom - self.top
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    parts: Vec<Vec<Stroke>>,
    current: usize,
    undoable: usize,
}

impl Game {
    pub fn new(part_count: usize) -> Self {
        Self { parts: vec![Vec::new(); part_count], current: 0, undoable: 0 }
    }

    pub fn restore(parts: Vec<Vec<Stroke>>, current: usize) -> Self {
        let undoable = parts.get(current).map_or(0, |part| part.len().min(MAX_UNDO));
        Self { parts, current, undoable }
    }

    pub fn parts(&self) -> &[Vec<Stroke>] {
        &self.parts
    }

    pub fn current(&self) -> usize {
        self.current
    }

    pub fn is_finished(&self) -> bool {
        self.current == self.parts.len()
    }

    pub fn is_current_empty(&self) -> bool {
        self.parts.get(self.current).is_none_or(Vec::is_empty)
    }

    pub fn is_untouched(&self) -> bool {
        self.parts.iter().all(Vec::is_empty)
    }

    pub fn can_undo(&self) -> bool {
        self.undoable > 0
    }

    pub fn add(&mut self, stroke: Stroke) {
        if let Some(part) = self.parts.get_mut(self.current) {
            part.push(stroke);
            self.undoable = (self.undoable + 1).min(MAX_UNDO);
        }
    }

    pub fn undo(&mut self) {
        if self.can_undo() {
            self.parts[self.current].pop();
            self.undoable -= 1;
        }
    }

    pub fn clear_current(&mut self) {
        if let Some(part) = self.parts.get_mut(self.current) {
            part.clear();
            self.undoable = 0;
        }
    }

    pub fn fold(&mut self) {
        if !self.is_current_empty() {
            self.current += 1;
            self.undoable = 0;
        }
    }

    pub fn visible_band(&self, part: usize) -> VisibleBand {
        let part_height = PAGE_HEIGHT / self.parts.len() as f64;
        let strip_above = if part == 0 { 0.0 } else { FOLD_STRIP };
        let strip_below = if part + 1 == self.parts.len() { 0.0 } else { FOLD_STRIP };

        VisibleBand {
            top: part as f64 * part_height - strip_above,
            bottom: (part + 1) as f64 * part_height + strip_below,
            strip_above,
            strip_below,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(x: i16) -> Stroke {
        Stroke::new(0, 1, 30, (x, 0))
    }

    fn game_with_dots(count: i16) -> Game {
        let mut game = Game::new(3);
        (0..count).for_each(|x| game.add(dot(x)));
        game
    }

    #[test]
    fn undo_is_limited_to_the_last_ten_strokes() {
        let mut game = game_with_dots(12);
        (0..20).for_each(|_| game.undo());
        assert_eq!(game.parts()[0], vec![dot(0), dot(1)]);
        assert!(!game.can_undo());
    }

    #[test]
    fn undo_never_reaches_into_the_folded_part() {
        let mut game = game_with_dots(1);
        game.fold();
        game.undo();
        assert_eq!(game.parts()[0], vec![dot(0)]);
    }

    #[test]
    fn clearing_only_affects_the_current_part() {
        let mut game = game_with_dots(1);
        game.fold();
        game.add(dot(7));
        game.clear_current();
        assert_eq!(game.parts(), [vec![dot(0)], vec![], vec![]]);
        assert!(!game.can_undo());
    }

    #[test]
    fn an_empty_part_cannot_be_folded_away() {
        let mut game = Game::new(3);
        game.fold();
        assert_eq!(game.current(), 0);
    }

    #[test]
    fn folding_the_last_part_finishes_the_game() {
        for part_count in PART_COUNTS {
            let mut game = Game::new(part_count);
            for _ in 0..part_count {
                assert!(!game.is_finished());
                game.add(dot(0));
                game.fold();
            }
            assert!(game.is_finished());
        }
    }

    #[test]
    fn only_a_strip_around_each_fold_is_visible() {
        let game = Game::new(3);
        let bands: Vec<_> = (0..3).map(|part| game.visible_band(part)).map(|b| (b.top, b.bottom)).collect();
        assert_eq!(bands, [(0.0, 1110.0), (870.0, 2100.0), (1860.0, 2970.0)]);
    }

    #[test]
    fn a_plain_sheet_is_visible_as_a_whole() {
        let whole = VisibleBand { top: 0.0, bottom: PAGE_HEIGHT, strip_above: 0.0, strip_below: 0.0 };
        assert_eq!(Game::new(1).visible_band(0), whole);
    }

    #[test]
    fn nearly_identical_points_are_skipped() {
        let mut stroke = dot(0);
        assert!(!stroke.extend_to((2, 1)));
        assert!(stroke.extend_to((3, 0)));
        assert_eq!(stroke.points, [(0, 0), (3, 0)]);
    }
}
