use crate::game::{Game, PAGE_HEIGHT, PAGE_WIDTH, Point, Stroke};
use crate::{guide, layout, palette, pen, render, share, storage};
use js_sys::Reflect;
use std::cell::RefCell;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;
use web_sys::{
    CanvasRenderingContext2d, Document, Event, EventTarget, File, HtmlButtonElement, HtmlCanvasElement, HtmlElement,
    PointerEvent, Storage, Window,
};

const STORAGE_KEY: &str = "monstermalspiel";
const DEFAULT_PEN: usize = 0;
const PALM_GUARD_MS: f64 = 1000.0;

#[derive(Clone, Copy)]
enum Question {
    NewSheet,
    Fold,
}

struct App {
    game: Option<Game>,
    color: u8,
    pen: usize,
    live_strokes: BTreeMap<i32, LiveStroke>,
    last_pencil_contact: f64,
    question: Option<Question>,
    picture_file: Option<File>,
    is_back_pressed: bool,
}

struct LiveStroke {
    stroke: Stroke,
    is_pencil: bool,
}

thread_local! {
    static APP: RefCell<App> = const {
        RefCell::new(App {
            game: None,
            color: palette::DEFAULT_COLOR,
            pen: DEFAULT_PEN,
            live_strokes: BTreeMap::new(),
            last_pencil_contact: f64::NEG_INFINITY,
            question: None,
            picture_file: None,
            is_back_pressed: false,
        })
    };
}

fn with_app<T>(action: impl FnOnce(&mut App) -> T) -> T {
    APP.with_borrow_mut(action)
}

#[wasm_bindgen(start)]
fn start() {
    for part_count in [3, 4] {
        let choice = format!("choose-{part_count}");
        element(&choice).set_inner_html(&guide::whole_page(part_count));
        on_click(&choice, move |app| app.start_game(part_count));
    }

    for index in 0..pen::PEN_COUNT {
        on_click(&pen_id(index), move |app| app.select_pen(index));
    }
    on_click("open-colors", App::open_colors);
    on_click("open-pens", |_| show_picker("pens"));
    on_click("colors", |_| hide_picker());
    on_click("pens", |_| hide_picker());

    on_click("undo", App::undo);
    let clear = element("clear");
    on(&clear, "pointerdown", |_| set_clear_held(true));
    for release in ["pointerup", "pointerleave", "pointercancel"] {
        on(&clear, release, |_| set_clear_held(false));
    }
    on(&clear, "animationend", |_| with_app(App::clear_part));
    on(&element("back"), "pointerdown", |_| with_app(|app| app.is_back_pressed = true));
    on_click("back", App::leave_empty_part);
    on_click("fold", |app| app.ask(Question::Fold));
    on_click("save", App::share_picture);
    on_click("restart", |app| app.ask(Question::NewSheet));
    on_click("no", App::dismiss_question);
    on_click("yes", App::confirm_question);

    let sheet = canvas("sheet");
    on_pointer(&sheet, "pointerdown", App::pointer_down);
    on_pointer(&sheet, "pointermove", App::pointer_move);
    on_pointer(&sheet, "pointerup", App::pointer_up);
    on_pointer(&sheet, "pointercancel", App::pointer_cancel);

    let flower = canvas("flower");
    on_pointer(&flower, "pointerdown", App::pick_color);
    on_pointer(&flower, "pointermove", App::pick_color);
    on(&flower, "pointerup", |_| hide_picker());

    on(&window(), "resize", |_| with_app(|app| app.show_screen()));

    with_app(|app| {
        app.game = load();
        app.show_screen();
    });
}

impl App {
    fn start_game(&mut self, part_count: usize) {
        self.game = Some(Game::new(part_count));
        self.save();
        self.show_screen();
    }

    fn show_screen(&mut self) {
        let (screen, is_finished) = match &self.game {
            None => ("start", false),
            Some(game) if game.is_finished() => ("final", true),
            Some(_) => ("draw", false),
        };
        set_body_attribute("data-screen", screen);
        hide_picker();

        if is_finished {
            self.show_picture();
        } else if self.game.is_some() {
            self.lay_out_sheet();
            self.redraw_sheet();
            self.refresh_tools();
        }
    }

    fn lay_out_sheet(&self) {
        let Some(game) = &self.game else { return };
        let band = game.visible_band(game.current());
        let desk = element("desk");
        let placement = layout::place_paper(
            f64::from(desk.client_width()),
            f64::from(desk.client_height()),
            f64::from(element("toolbar").offset_height()),
            &band,
        );
        let scale = placement.scale;

        let set_length = |id: &str, property: &str, pixels: f64| {
            let _ = element(id).style().set_property(property, &format!("{pixels}px"));
        };
        set_length("pens", "--page-unit", scale);
        set_length("paper", "left", placement.left);
        set_length("paper", "top", placement.top);
        set_length("paper", "width", PAGE_WIDTH * scale);
        set_length("paper", "height", band.height() * scale);
        set_length("strip-above", "height", band.strip_above * scale);
        set_length("strip-below", "height", band.strip_below * scale);
        element("strip-above").set_hidden(band.strip_above == 0.0);
        element("strip-below").set_hidden(band.strip_below == 0.0);

        let device_scale = scale * window().device_pixel_ratio();
        let sheet = canvas("sheet");
        sheet.set_width((PAGE_WIDTH * device_scale).round() as u32);
        sheet.set_height((band.height() * device_scale).round() as u32);
        let _ =
            render::context(&sheet).set_transform(device_scale, 0.0, 0.0, device_scale, 0.0, -band.top * device_scale);
    }

    fn redraw_sheet(&self) {
        let Some(game) = &self.game else { return };
        let ctx = sheet_context();
        render::draw_page(&ctx, game);
        self.live_strokes.values().for_each(|live| render::draw_stroke(&ctx, &live.stroke));
    }

    fn refresh_tools(&self) {
        let Some(game) = &self.game else { return };
        button("undo").set_disabled(!game.can_undo());
        button("fold").set_disabled(game.is_current_empty());
        element("clear").set_hidden(game.is_current_empty());
        element("back").set_hidden(!game.is_current_empty());

        let set_variable = |id: &str, name: &str, value: &str| {
            let _ = element(id).style().set_property(name, value);
        };
        set_variable("draw", "--color", &palette::css(self.color));
        set_variable("open-pens", "--relative-width", &pen::relative_width(self.pen).to_string());
        for index in 0..pen::PEN_COUNT {
            let id = pen_id(index);
            set_variable(&id, "--pen-width", &pen::width(index).to_string());
            let _ = element(&id).set_attribute("aria-pressed", &(index == self.pen).to_string());
        }
    }

    fn open_colors(&mut self) {
        show_picker("colors");
        self.draw_flower();
    }

    fn draw_flower(&self) {
        let flower = canvas("flower");
        let size = f64::from(flower.client_width());
        let ratio = window().device_pixel_ratio();
        flower.set_width((size * ratio).round() as u32);
        flower.set_height((size * ratio).round() as u32);

        let ctx = render::context(&flower);
        let _ = ctx.scale(ratio, ratio);
        render::draw_flower(&ctx, size, self.color);
    }

    fn select_pen(&mut self, pen: usize) {
        self.pen = pen;
        self.refresh_tools();
    }

    fn pick_color(&mut self, event: &PointerEvent) {
        if event.buttons() == 0 {
            return;
        }
        let flower = canvas("flower");
        let bounds = flower.get_bounding_client_rect();
        let x = f64::from(event.client_x()) - bounds.left();
        let y = f64::from(event.client_y()) - bounds.top();

        if let Some(color) = palette::nearest_seed(x, y, bounds.width()).filter(|&color| color != self.color) {
            self.color = color;
            self.refresh_tools();
            self.draw_flower();
        }
    }

    fn pointer_down(&mut self, event: &PointerEvent) {
        let is_pencil = event.pointer_type() == "pen";
        if is_pencil {
            self.last_pencil_contact = event.time_stamp();
            self.drop_palm_strokes();
        } else if self.is_probably_palm(event) {
            return;
        }

        let Some(&start) = self.page_points(event).last() else { return };
        let _ = canvas("sheet").set_pointer_capture(event.pointer_id());
        let stroke = Stroke::new(self.color, pen::width(self.pen), start);
        render::draw_start(&sheet_context(), &stroke);
        self.live_strokes.insert(event.pointer_id(), LiveStroke { stroke, is_pencil });
    }

    fn pointer_move(&mut self, event: &PointerEvent) {
        let points = self.page_points(event);
        let Some(live) = self.live_strokes.get_mut(&event.pointer_id()) else { return };
        if live.is_pencil {
            self.last_pencil_contact = event.time_stamp();
        }

        let ctx = sheet_context();
        for point in points {
            if live.stroke.extend_to(point) {
                render::draw_newest_segment(&ctx, &live.stroke);
            }
        }
    }

    fn pointer_up(&mut self, event: &PointerEvent) {
        if let Some(live) = self.live_strokes.remove(&event.pointer_id()) {
            render::draw_end(&sheet_context(), &live.stroke);
            self.commit(live.stroke);
        }
    }

    fn pointer_cancel(&mut self, event: &PointerEvent) {
        if self.live_strokes.remove(&event.pointer_id()).is_some() {
            self.redraw_sheet();
        }
    }

    fn is_probably_palm(&self, event: &PointerEvent) -> bool {
        let is_pencil_down = self.live_strokes.values().any(|live| live.is_pencil);
        is_pencil_down || event.time_stamp() - self.last_pencil_contact < PALM_GUARD_MS
    }

    fn drop_palm_strokes(&mut self) {
        let count_before = self.live_strokes.len();
        self.live_strokes.retain(|_, live| live.is_pencil);
        if self.live_strokes.len() < count_before {
            self.redraw_sheet();
        }
    }

    fn page_points(&self, event: &PointerEvent) -> Vec<Point> {
        let Some(game) = &self.game else { return Vec::new() };
        let bounds = canvas("sheet").get_bounding_client_rect();
        let units_per_pixel = PAGE_WIDTH / bounds.width();
        let top = game.visible_band(game.current()).top;

        let to_page = |event: &PointerEvent| {
            let x = (f64::from(event.client_x()) - bounds.left()) * units_per_pixel;
            let y = (f64::from(event.client_y()) - bounds.top()) * units_per_pixel + top;
            (clamp_to_page(x, PAGE_WIDTH), clamp_to_page(y, PAGE_HEIGHT))
        };
        intermediate_events(event).iter().map(to_page).collect()
    }

    fn commit(&mut self, stroke: Stroke) {
        if let Some(game) = &mut self.game {
            game.add(stroke);
        }
        self.save();
        self.refresh_tools();
    }

    fn commit_live_strokes(&mut self) {
        for live in std::mem::take(&mut self.live_strokes).into_values() {
            self.commit(live.stroke);
        }
    }

    fn undo(&mut self) {
        if let Some(game) = &mut self.game {
            game.undo();
        }
        self.save();
        self.redraw_sheet();
        self.refresh_tools();
    }

    fn leave_empty_part(&mut self) {
        // Releasing the clear button lands here, because this button has just taken its place.
        if !std::mem::take(&mut self.is_back_pressed) {
            return;
        }

        if self.game.as_ref().is_some_and(Game::is_untouched) {
            self.discard_game();
        } else {
            self.ask(Question::NewSheet);
        }
    }

    fn discard_game(&mut self) {
        self.game = None;
        self.picture_file = None;
        self.save();
        self.show_screen();
    }

    fn ask(&mut self, question: Question) {
        self.commit_live_strokes();
        let Some(game) = &self.game else { return };
        let figure = match question {
            Question::NewSheet => icon("blank"),
            Question::Fold if game.current() + 1 == game.parts().len() => guide::whole_page(game.parts().len()),
            Question::Fold => guide::single_part(game.parts().len(), game.current() + 1),
        };
        element("figure").set_inner_html(&figure);
        let answer_style = match question {
            Question::Fold => "action go",
            Question::NewSheet => "action danger",
        };
        element("yes").set_class_name(answer_style);
        self.question = Some(question);
        set_body_attribute("data-asking", "true");
    }

    fn dismiss_question(&mut self) {
        self.question = None;
        set_body_attribute("data-asking", "false");
        if self.game.as_ref().is_some_and(|game| !game.is_finished()) {
            self.redraw_sheet();
        }
    }

    fn confirm_question(&mut self) {
        let question = self.question;
        self.dismiss_question();
        match question {
            Some(Question::NewSheet) => self.discard_game(),
            Some(Question::Fold) => self.fold(),
            None => {}
        }
    }

    fn clear_part(&mut self) {
        set_clear_held(false);
        self.live_strokes.clear();
        if let Some(game) = &mut self.game {
            game.clear_current();
        }
        self.save();
        self.redraw_sheet();
        self.refresh_tools();
    }

    fn fold(&mut self) {
        if let Some(game) = &mut self.game {
            game.fold();
        }
        self.save();
        self.show_screen();
    }

    fn show_picture(&mut self) {
        if self.picture_file.is_some() {
            return;
        }
        let Some(game) = &self.game else { return };
        let picture = canvas("picture");
        picture.set_width(PAGE_WIDTH as u32);
        picture.set_height(PAGE_HEIGHT as u32);
        render::draw_page(&render::context(&picture), game);

        button("save").set_disabled(true);
        share::render_file(&picture, |file| {
            with_app(|app| app.picture_file = Some(file));
            button("save").set_disabled(false);
        });
    }

    fn share_picture(&mut self) {
        if let Some(file) = &self.picture_file {
            share::share_or_download(file);
        }
    }

    fn save(&self) {
        let Some(storage) = local_storage() else { return };
        let _ = match &self.game {
            Some(game) => storage.set_item(STORAGE_KEY, &storage::encode(game)),
            None => storage.remove_item(STORAGE_KEY),
        };
    }
}

fn load() -> Option<Game> {
    let text = local_storage()?.get_item(STORAGE_KEY).ok()??;
    storage::decode(&text)
}

fn local_storage() -> Option<Storage> {
    window().local_storage().ok()?
}

fn clamp_to_page(value: f64, page_length: f64) -> i16 {
    value.round().clamp(0.0, page_length) as i16
}

fn intermediate_events(event: &PointerEvent) -> Vec<PointerEvent> {
    let is_supported = Reflect::has(event, &"getCoalescedEvents".into()).unwrap_or(false);
    let events: Vec<PointerEvent> = if is_supported {
        event.get_coalesced_events().iter().map(|event| event.unchecked_into()).collect()
    } else {
        Vec::new()
    };
    if events.is_empty() { vec![event.clone()] } else { events }
}

fn on_click(id: &str, action: impl Fn(&mut App) + 'static) {
    on(&element(id), "click", move |_| with_app(&action));
}

fn on_pointer(target: &EventTarget, kind: &str, action: impl Fn(&mut App, &PointerEvent) + 'static) {
    on(target, kind, move |event| with_app(|app| action(app, event.unchecked_ref())));
}

fn on(target: &EventTarget, kind: &str, action: impl Fn(Event) + 'static) {
    let listener = Closure::<dyn Fn(Event)>::new(action);
    let _ = target.add_event_listener_with_callback(kind, listener.as_ref().unchecked_ref());
    listener.forget();
}

fn set_clear_held(is_held: bool) {
    let _ = element("clear").set_attribute("data-held", &is_held.to_string());
}

fn show_picker(name: &str) {
    set_body_attribute("data-picker", name);
}

fn hide_picker() {
    set_body_attribute("data-picker", "none");
}

fn icon(name: &str) -> String {
    format!(r##"<svg class="icon" viewBox="0 0 24 24"><use href="#{name}"/></svg>"##)
}

fn pen_id(pen: usize) -> String {
    format!("pen-{pen}")
}

fn window() -> Window {
    web_sys::window().unwrap()
}

fn document() -> Document {
    window().document().unwrap()
}

fn set_body_attribute(name: &str, value: &str) {
    let _ = document().body().unwrap().set_attribute(name, value);
}

fn element(id: &str) -> HtmlElement {
    document().get_element_by_id(id).unwrap().unchecked_into()
}

fn button(id: &str) -> HtmlButtonElement {
    element(id).unchecked_into()
}

fn canvas(id: &str) -> HtmlCanvasElement {
    element(id).unchecked_into()
}

fn sheet_context() -> CanvasRenderingContext2d {
    render::context(&canvas("sheet"))
}
