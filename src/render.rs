use crate::painting::Painting;
use crate::palette::{self, FULL_CIRCLE};
use crate::sampler;
use crate::wet_stroke::{Area, WetStroke};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

const SELECTED_SEED_SCALE: f64 = 1.6;
const WHITE: u8 = 0;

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
    put_pixels(ctx, &painting.view(area, wet_strokes), area.width(), area.left, area.top - canvas_top);
}

fn put_pixels(ctx: &CanvasRenderingContext2d, pixels: &[u8], width: usize, left: i32, top: i32) {
    let image = ImageData::new_with_u8_clamped_array(Clamped(pixels), width as u32);
    let _ = image.and_then(|image| ctx.put_image_data(&image, f64::from(left), f64::from(top)));
}

pub struct PaintedFlower {
    canvas: HtmlCanvasElement,
    water: u8,
}

impl PaintedFlower {
    pub fn new(size: u32, water: u8) -> Self {
        let document = web_sys::window().unwrap().document().unwrap();
        let canvas: HtmlCanvasElement = document.create_element("canvas").unwrap().unchecked_into();
        canvas.set_width(size);
        canvas.set_height(size);

        let ctx = context(&canvas);
        put_pixels(&ctx, &sampler::painted_flower(size as usize, water), size as usize, 0, 0);
        outline_seed(&ctx, f64::from(size), WHITE, 1.0, "rgba(59,42,85,0.3)", 1.0 / 300.0);
        Self { canvas, water }
    }

    pub fn shows(&self, size: u32, water: u8) -> bool {
        self.canvas.width() == size && self.water == water
    }

    pub fn draw(&self, ctx: &CanvasRenderingContext2d, selected: u8) {
        let size = f64::from(self.canvas.width());
        let _ = ctx.draw_image_with_html_canvas_element(&self.canvas, 0.0, 0.0);

        let seed = palette::seed(usize::from(selected), size);
        ctx.save();
        ctx.begin_path();
        let _ = ctx.arc(seed.x, seed.y, seed.radius * SELECTED_SEED_SCALE, 0.0, FULL_CIRCLE);
        ctx.clip();
        let _ = ctx.translate(seed.x, seed.y);
        let _ = ctx.scale(SELECTED_SEED_SCALE, SELECTED_SEED_SCALE);
        let _ = ctx.draw_image_with_html_canvas_element(&self.canvas, -seed.x, -seed.y);
        ctx.restore();
        outline_seed(ctx, size, selected, SELECTED_SEED_SCALE, "#3b2a55", 1.0 / 130.0);
    }
}

fn outline_seed(ctx: &CanvasRenderingContext2d, size: f64, index: u8, scale: f64, color: &str, relative_width: f64) {
    let seed = palette::seed(usize::from(index), size);
    ctx.begin_path();
    let _ = ctx.arc(seed.x, seed.y, seed.radius * scale, 0.0, FULL_CIRCLE);
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(size * relative_width);
    ctx.stroke();
}
