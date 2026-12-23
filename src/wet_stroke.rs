use crate::game::{Point, Stroke, VisibleBand};
use crate::palette::Rgb;
use crate::paper;
use crate::pigment::Film;
use crate::water::{self, Dilution};
use std::rc::Rc;

const RIM_VARIATION: f32 = 1.25;
const EDGE_SOFTNESS: f32 = 2.0;
const EDGE_WOBBLE: f32 = 5.0;
const CURVE_STEP: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Area {
    pub const EMPTY: Area = Area { left: i32::MAX, top: i32::MAX, right: i32::MIN, bottom: i32::MIN };

    pub fn width(&self) -> usize {
        (self.right - self.left).max(0) as usize
    }

    pub fn height(&self) -> usize {
        (self.bottom - self.top).max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    pub fn union(self, other: Area) -> Area {
        Area {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    pub fn intersection(self, other: Area) -> Area {
        Area {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    fn around(points: &[(f32, f32)], reach: f32) -> Area {
        points.iter().fold(Area::EMPTY, |area, &(x, y)| {
            area.union(Area {
                left: (x - reach).floor() as i32,
                top: (y - reach).floor() as i32,
                right: (x + reach).ceil() as i32 + 1,
                bottom: (y + reach).ceil() as i32 + 1,
            })
        })
    }
}

/// One stroke as a single connected puddle: every point only knows its distance to the brush path,
/// so crossing or slowing down inside a stroke never adds paint.
pub struct WetStroke {
    area: Area,
    painted: Area,
    squared_distances: Vec<f32>,
    radius: f32,
    film: Rc<Film>,
    dilution: Dilution,
    unevenness: f32,
    band: VisibleBand,
}

impl WetStroke {
    pub fn new(stroke: &Stroke, area: Area, band: VisibleBand) -> Self {
        let dilution = water::dilution(stroke.water);
        Self {
            area,
            painted: Area::EMPTY,
            squared_distances: vec![f32::INFINITY; area.width() * area.height()],
            radius: f32::from(stroke.width) / 2.0,
            film: water::film(stroke.color, stroke.water),
            dilution,
            unevenness: water::unevenness(stroke.color),
            band,
        }
    }

    pub fn complete(stroke: &Stroke, page: Area, band: VisibleBand) -> Self {
        let points: Vec<_> = stroke.points.iter().map(|&point| to_f32(point)).collect();
        let area = Area::around(&points, reach(f32::from(stroke.width) / 2.0)).intersection(page);
        let mut wet = Self::new(stroke, area, band);
        wet.start(stroke);
        for end in 2..=stroke.points.len() {
            wet.follow(&stroke.points[..end]);
        }
        wet.finish(stroke);
        wet
    }

    pub fn painted_area(&self) -> Area {
        self.painted
    }

    pub fn start(&mut self, stroke: &Stroke) -> Area {
        let start = to_f32(stroke.points[0]);
        self.trace(&[start, start])
    }

    pub fn follow(&mut self, points: &[Point]) -> Area {
        match points[..] {
            [first, second] => self.trace(&[to_f32(first), midpoint(first, second)]),
            [.., a, b, c] => self.trace(&flatten_curve(midpoint(a, b), to_f32(b), midpoint(b, c))),
            _ => Area::EMPTY,
        }
    }

    pub fn finish(&mut self, stroke: &Stroke) -> Area {
        match stroke.points[..] {
            [.., before_last, last] => self.trace(&[midpoint(before_last, last), to_f32(last)]),
            _ => Area::EMPTY,
        }
    }

    fn trace(&mut self, path: &[(f32, f32)]) -> Area {
        path.windows(2).fold(Area::EMPTY, |touched, ends| touched.union(self.trace_line(ends[0], ends[1])))
    }

    fn trace_line(&mut self, from: (f32, f32), to: (f32, f32)) -> Area {
        let touched = Area::around(&[from, to], reach(self.radius)).intersection(self.area);
        if touched.is_empty() {
            return Area::EMPTY;
        }

        self.painted = self.painted.union(touched);

        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let squared_length = (dx * dx + dy * dy).max(1e-6);
        for y in touched.top..touched.bottom {
            let row = (y - self.area.top) as usize * self.area.width();
            let start = row + (touched.left - self.area.left) as usize;
            let distances = &mut self.squared_distances[start..start + touched.width()];
            let py = y as f32 - from.1;
            for (offset, distance) in distances.iter_mut().enumerate() {
                let px = (touched.left + offset as i32) as f32 - from.0;
                let along = ((px * dx + py * dy) / squared_length).clamp(0.0, 1.0);
                let (ex, ey) = (px - along * dx, py - along * dy);
                *distance = distance.min(ex * ex + ey * ey);
            }
        }
        touched
    }

    pub fn paint_onto(&self, pixels: &mut [u8], area: Area) {
        let shared = self.painted.intersection(area);
        for y in shared.top..shared.bottom {
            let row = (y - area.top) as usize * area.width();
            for x in shared.left..shared.right {
                let start = (row + (x - area.left) as usize) * 4;
                let pixel = &mut pixels[start..start + 4];
                let (r, g, b) = self.paint_over((pixel[0], pixel[1], pixel[2]), x, y);
                pixel.copy_from_slice(&[r, g, b, 255]);
            }
        }
    }

    #[inline]
    fn paint_over(&self, ground: Rgb, x: i32, y: i32) -> Rgb {
        let index = (y - self.area.top) as usize * self.area.width() + (x - self.area.left) as usize;
        let squared_distance = self.squared_distances[index];
        if squared_distance >= reach(self.radius).powi(2) {
            return ground;
        }

        let (column, row) = (x as usize, y as usize);
        let wobble = EDGE_WOBBLE.min(self.radius * 0.35) * paper::fraying(column, row);
        let inside = self.radius + wobble - squared_distance.sqrt();
        let coverage = (inside / EDGE_SOFTNESS + 0.5).clamp(0.0, 1.0) * self.fade_beyond_folds(y as f32);
        if coverage == 0.0 {
            return ground;
        }

        self.film.paint_over(
            ground,
            self.thickness(inside, paper::pooling(column, row), paper::rim_variation(column, row)),
            coverage,
        )
    }

    #[inline]
    fn thickness(&self, inside: f32, pooling: f32, rim_variation: f32) -> f32 {
        let rim_width = (self.radius * 0.16).clamp(1.5, 7.0);
        let rim = (1.0 - inside.max(0.0) / (3.0 * rim_width)).max(0.0);
        let pigment_at_rim = self.dilution.pigment_at_rim * (1.0 + RIM_VARIATION * rim_variation);
        let settled = (self.unevenness * self.dilution.pooling * pooling).exp();
        self.dilution.thickness * settled * (1.0 + pigment_at_rim * rim * rim)
    }

    #[inline]
    fn fade_beyond_folds(&self, y: f32) -> f32 {
        let distance_to_end =
            |strip: f64, end: f32| if strip > 0.0 { (end / strip as f32).clamp(0.0, 1.0) } else { 1.0 };
        distance_to_end(self.band.strip_above, y - self.band.top as f32)
            * distance_to_end(self.band.strip_below, self.band.bottom as f32 - y)
    }
}

fn reach(radius: f32) -> f32 {
    radius + EDGE_WOBBLE + EDGE_SOFTNESS
}

fn flatten_curve(from: (f32, f32), control: (f32, f32), to: (f32, f32)) -> Vec<(f32, f32)> {
    let length = (control.0 - from.0).hypot(control.1 - from.1) + (to.0 - control.0).hypot(to.1 - control.1);
    let bend = (from.0 - 2.0 * control.0 + to.0).hypot(from.1 - 2.0 * control.1 + to.1);
    let steps = if bend < 0.5 { 1 } else { (length / CURVE_STEP).ceil().clamp(2.0, 24.0) as usize };
    let point_at = |step: usize| {
        let t = step as f32 / steps as f32;
        let blend = |a: f32, b: f32, c: f32| (1.0 - t).powi(2) * a + 2.0 * t * (1.0 - t) * b + t * t * c;
        (blend(from.0, control.0, to.0), blend(from.1, control.1, to.1))
    };
    (0..=steps).map(point_at).collect()
}

fn to_f32((x, y): Point) -> (f32, f32) {
    (f32::from(x), f32::from(y))
}

fn midpoint(a: Point, b: Point) -> (f32, f32) {
    let ((ax, ay), (bx, by)) = (to_f32(a), to_f32(b));
    ((ax + bx) / 2.0, (ay + by) / 2.0)
}
