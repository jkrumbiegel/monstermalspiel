use crate::game::{Game, PAGE_HEIGHT, PAGE_WIDTH, Point, Stroke};
use crate::palette::{self, COLOR_COUNT, FULL_CIRCLE};
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

const SELECTED_SEED_SCALE: f64 = 1.45;

pub fn context(canvas: &HtmlCanvasElement) -> CanvasRenderingContext2d {
    canvas.get_context("2d").unwrap().unwrap().unchecked_into()
}

pub fn draw_page(ctx: &CanvasRenderingContext2d, game: &Game) {
    ctx.set_fill_style_str("white");
    ctx.fill_rect(0.0, 0.0, PAGE_WIDTH, PAGE_HEIGHT);

    for (part, strokes) in game.parts().iter().enumerate() {
        let band = game.visible_band(part);
        ctx.save();
        ctx.begin_path();
        ctx.rect(0.0, band.top, PAGE_WIDTH, band.height());
        ctx.clip();
        strokes.iter().for_each(|stroke| draw_stroke(ctx, stroke));
        ctx.restore();
    }
}

pub fn draw_stroke(ctx: &CanvasRenderingContext2d, stroke: &Stroke) {
    draw_start(ctx, stroke);
    apply_pen(ctx, stroke);
    ctx.begin_path();
    for end in 1..stroke.points.len() {
        trace_segment(ctx, &stroke.points[..=end]);
    }
    ctx.stroke();
    draw_end(ctx, stroke);
}

pub fn draw_start(ctx: &CanvasRenderingContext2d, stroke: &Stroke) {
    let (x, y) = to_f64(stroke.points[0]);
    ctx.set_fill_style_str(&palette::css(stroke.color));
    ctx.begin_path();
    let _ = ctx.arc(x, y, f64::from(stroke.width) / 2.0, 0.0, FULL_CIRCLE);
    ctx.fill();
}

pub fn draw_newest_segment(ctx: &CanvasRenderingContext2d, stroke: &Stroke) {
    apply_pen(ctx, stroke);
    ctx.begin_path();
    trace_segment(ctx, &stroke.points);
    ctx.stroke();
}

pub fn draw_end(ctx: &CanvasRenderingContext2d, stroke: &Stroke) {
    if let [.., before_last, last] = stroke.points[..] {
        let (from, to) = (midpoint(before_last, last), to_f64(last));
        apply_pen(ctx, stroke);
        ctx.begin_path();
        ctx.move_to(from.0, from.1);
        ctx.line_to(to.0, to.1);
        ctx.stroke();
    }
}

fn apply_pen(ctx: &CanvasRenderingContext2d, stroke: &Stroke) {
    ctx.set_stroke_style_str(&palette::css(stroke.color));
    ctx.set_line_width(f64::from(stroke.width));
    ctx.set_line_cap("round");
    ctx.set_line_join("round");
}

fn trace_segment(ctx: &CanvasRenderingContext2d, points: &[Point]) {
    match points[..] {
        [first, second] => {
            let (from, to) = (to_f64(first), midpoint(first, second));
            ctx.move_to(from.0, from.1);
            ctx.line_to(to.0, to.1);
        }
        [.., a, b, c] => {
            let (from, control, to) = (midpoint(a, b), to_f64(b), midpoint(b, c));
            ctx.move_to(from.0, from.1);
            ctx.quadratic_curve_to(control.0, control.1, to.0, to.1);
        }
        _ => {}
    }
}

fn to_f64((x, y): Point) -> (f64, f64) {
    (f64::from(x), f64::from(y))
}

fn midpoint(a: Point, b: Point) -> (f64, f64) {
    ((f64::from(a.0) + f64::from(b.0)) / 2.0, (f64::from(a.1) + f64::from(b.1)) / 2.0)
}

pub fn draw_flower(ctx: &CanvasRenderingContext2d, size: f64, selected: u8) {
    ctx.clear_rect(0.0, 0.0, size, size);
    let unselected = (0..COLOR_COUNT as u8).filter(|&index| index != selected);
    unselected.for_each(|index| draw_seed(ctx, size, index, 1.0));

    ctx.save();
    ctx.set_shadow_color("rgba(0,0,0,0.6)");
    ctx.set_shadow_blur(size / 40.0);
    draw_seed(ctx, size, selected, SELECTED_SEED_SCALE * 1.2);
    ctx.restore();
    ctx.set_stroke_style_str("white");
    ctx.set_line_width(size / 90.0);
    ctx.stroke();
}

fn draw_seed(ctx: &CanvasRenderingContext2d, flower_size: f64, index: u8, scale: f64) {
    let seed = palette::seed(usize::from(index), flower_size);
    ctx.set_fill_style_str(&palette::css(index));
    ctx.begin_path();
    let _ = ctx.arc(seed.x, seed.y, seed.radius * scale, 0.0, FULL_CIRCLE);
    ctx.fill();
    ctx.set_stroke_style_str("rgba(59,42,85,0.3)");
    ctx.set_line_width(flower_size / 300.0);
    ctx.stroke();
}
