use crate::game::{Game, Point, Stroke};
use crate::palette::COLOR_COUNT;
use crate::water::WATER_LEVELS;
use std::fmt::Write;
use std::str::FromStr;

const FORMAT_VERSION: &str = "2";

pub fn encode(game: &Game) -> String {
    let mut text = format!("{FORMAT_VERSION} {} {}", game.parts().len(), game.current());
    for (part, strokes) in game.parts().iter().enumerate() {
        for stroke in strokes {
            encode_stroke(&mut text, part, stroke);
        }
    }
    text
}

fn encode_stroke(text: &mut String, part: usize, stroke: &Stroke) {
    let _ = write!(text, "\n{part} {} {} {}", stroke.color, stroke.water, stroke.width);
    let mut previous: Point = (0, 0);
    for &(x, y) in &stroke.points {
        let _ = write!(text, " {} {}", x - previous.0, y - previous.1);
        previous = (x, y);
    }
}

pub fn decode(text: &str) -> Option<Game> {
    let mut lines = text.lines();
    let mut header = lines.next()?.split(' ');
    if header.next()? != FORMAT_VERSION {
        return None;
    }

    let part_count: usize = parse_next(&mut header)?;
    let current: usize = parse_next(&mut header)?;
    if !matches!(part_count, 3 | 4) || current > part_count {
        return None;
    }

    let mut parts = vec![Vec::new(); part_count];
    for line in lines {
        let (part, stroke) = decode_stroke(line)?;
        parts.get_mut(part)?.push(stroke);
    }
    Some(Game::restore(parts, current))
}

fn decode_stroke(line: &str) -> Option<(usize, Stroke)> {
    let mut fields = line.split(' ');
    let part = parse_next(&mut fields)?;
    let color: u8 = parse_next(&mut fields)?;
    let water: u8 = parse_next(&mut fields)?;
    let width = parse_next(&mut fields)?;

    let deltas: Vec<i16> = fields.map(|field| field.parse().ok()).collect::<Option<_>>()?;
    if usize::from(color) >= COLOR_COUNT
        || usize::from(water) >= WATER_LEVELS
        || deltas.is_empty()
        || !deltas.len().is_multiple_of(2)
    {
        return None;
    }

    let mut points: Vec<Point> = Vec::with_capacity(deltas.len() / 2);
    let mut position: Point = (0, 0);
    for delta in deltas.chunks_exact(2) {
        position = (position.0.checked_add(delta[0])?, position.1.checked_add(delta[1])?);
        points.push(position);
    }
    Some((part, Stroke { color, water, width, points }))
}

fn parse_next<'a, T: FromStr>(fields: &mut impl Iterator<Item = &'a str>) -> Option<T> {
    fields.next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_survives_a_round_trip() {
        let mut game = Game::new(4);
        game.add(Stroke { color: 3, water: 2, width: 30, points: vec![(5, 5), (-20, 900), (2100, 40)] });
        game.fold();
        game.add(Stroke::new(99, 0, 160, (7, 800)));

        assert_eq!(decode(&encode(&game)), Some(game));
    }

    #[test]
    fn broken_data_is_rejected() {
        for text in [
            "",
            "1 3 0",
            "2 5 0",
            "2 3 4",
            "2 3 0\n0 1 1 30",
            "2 3 0\n0 1 1 30 5",
            "2 3 0\n3 1 1 30 5 5",
            "2 3 0\n0 100 1 30 5 5",
            "2 3 0\n0 1 4 30 5 5",
        ] {
            assert_eq!(decode(text), None, "{text:?}");
        }
    }
}
