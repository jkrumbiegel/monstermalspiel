use crate::painting::Painting;
use crate::palette::{self, COLOR_COUNT, FULL_CIRCLE};
use crate::wet_stroke::{Area, WetStroke};
use crate::{paper, sampler};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

const SELECTED_TABLET_SCALE: f64 = 1.4;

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
    let mut pixels = painting.view(area, wet_strokes);
    paper::add_grain(&mut pixels, area.left as usize, area.top as usize, area.width());
    put_pixels(ctx, &pixels, area.width(), area.left, area.top - canvas_top);
}

fn put_pixels(ctx: &CanvasRenderingContext2d, pixels: &[u8], width: usize, left: i32, top: i32) {
    let image = ImageData::new_with_u8_clamped_array(Clamped(pixels), width as u32);
    let _ = image.and_then(|image| ctx.put_image_data(&image, f64::from(left), f64::from(top)));
}

pub fn show_trial(ctx: &CanvasRenderingContext2d, width: u32, height: u32, color: u8, water: u8, pen_width: u16) {
    if width == 0 || height == 0 {
        return;
    }
    let mut pixels = sampler::trial_sheet(width as usize, height as usize, color, water, pen_width);
    paper::add_grain(&mut pixels, 0, 0, width as usize);
    put_pixels(ctx, &pixels, width as usize, 0, 0);
}

pub fn draw_paint_box(ctx: &CanvasRenderingContext2d, size: f64, selected: u8) {
    ctx.clear_rect(0.0, 0.0, size, size);
    for color in (0..COLOR_COUNT as u8).filter(|&color| color != selected) {
        draw_tablet(ctx, size, color, 1.0, "rgba(255,255,255,0.2)", 1.0 / 400.0);
    }
    draw_tablet(ctx, size, selected, SELECTED_TABLET_SCALE, "#fff", 1.0 / 90.0);
}

fn draw_tablet(ctx: &CanvasRenderingContext2d, size: f64, color: u8, scale: f64, rim: &str, relative_rim_width: f64) {
    let seed = palette::seed(usize::from(color), size);
    ctx.begin_path();
    let _ = ctx.arc(seed.x, seed.y, seed.radius * scale, 0.0, FULL_CIRCLE);
    ctx.set_fill_style_str(&palette::css(palette::rgb(color)));
    ctx.fill();
    ctx.set_stroke_style_str(rim);
    ctx.set_line_width(size * relative_rim_width);
    ctx.stroke();
}
