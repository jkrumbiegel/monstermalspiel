use js_sys::{Array, Function, Reflect};
use wasm_bindgen::prelude::*;
use web_sys::{File, FilePropertyBag, HtmlAnchorElement, HtmlCanvasElement, ShareData, Url};

const FILE_NAME: &str = "monster.jpg";
const FILE_TYPE: &str = "image/jpeg";
const JPEG_QUALITY: f64 = 0.93;

pub fn render_file(canvas: &HtmlCanvasElement, on_ready: impl FnOnce(File) + 'static) {
    let callback = Closure::once_into_js(move |blob: JsValue| {
        if let Some(file) = file_from_blob(&blob) {
            on_ready(file);
        }
    });
    let _ = canvas.to_blob_with_type_and_encoder_options(callback.unchecked_ref(), FILE_TYPE, &JPEG_QUALITY.into());
}

fn file_from_blob(blob: &JsValue) -> Option<File> {
    if blob.is_null() {
        return None;
    }
    let options = FilePropertyBag::new();
    options.set_type(FILE_TYPE);
    File::new_with_blob_sequence_and_options(&Array::of1(blob), FILE_NAME, &options).ok()
}

pub fn share_or_download(file: &File) {
    let data = ShareData::new();
    data.set_files(&Array::of1(file));

    if can_share(&data) {
        let ignore_dismissal = Closure::once_into_js(|_: JsValue| {});
        let promise = web_sys::window().unwrap().navigator().share_with_data(&data);
        let _ = Reflect::get(&promise, &"catch".into())
            .and_then(|catch| catch.unchecked_into::<Function>().call1(&promise, &ignore_dismissal));
    } else {
        download(file);
    }
}

fn can_share(data: &ShareData) -> bool {
    let navigator = web_sys::window().unwrap().navigator();
    Reflect::get(&navigator, &"canShare".into())
        .ok()
        .and_then(|can_share| can_share.dyn_into::<Function>().ok())
        .and_then(|can_share| can_share.call1(&navigator, data).ok())
        .is_some_and(|answer| answer.is_truthy())
}

fn download(file: &File) {
    let document = web_sys::window().unwrap().document().unwrap();
    let link: HtmlAnchorElement = document.create_element("a").unwrap().unchecked_into();
    if let Ok(url) = Url::create_object_url_with_blob(file) {
        link.set_href(&url);
        link.set_download(FILE_NAME);
        link.click();
    }
}
