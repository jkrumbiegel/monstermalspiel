use crate::painting::Painting;
use crate::palette::{self, COLOR_COUNT, FULL_CIRCLE};
use crate::wet_stroke::{Area, WetStroke};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

const SELECTED_SEED_SCALE: f64 = 1.45;

pub fn context(canvas: &HtmlCanvasElement) -> CanvasRenderingContext2d {
    canvas.get_context("2d").unwrap().unwrap().unchecked_into()
}

pub fn show_painting(
    ctx: &CanvasRenderingContext2d,
    painting: &Painting,
    wet_strokes: &[&WetStroke],
    area: Area,
    canvas_top: i32,
) {
    if area.is_empty() {
        return;
    }
    let pixels = painting.view(area, wet_strokes);
    let image = ImageData::new_with_u8_clamped_array(Clamped(&pixels), area.width() as u32);
    let _ = image.and_then(|image| ctx.put_image_data(&image, f64::from(area.left), f64::from(area.top - canvas_top)));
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
    ctx.set_fill_style_str(&palette::css(palette::rgb(index)));
    ctx.begin_path();
    let _ = ctx.arc(seed.x, seed.y, seed.radius * scale, 0.0, FULL_CIRCLE);
    ctx.fill();
    ctx.set_stroke_style_str("rgba(59,42,85,0.3)");
    ctx.set_line_width(flower_size / 300.0);
    ctx.stroke();
}
