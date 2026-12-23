pub mod bands;
pub mod game;
pub mod layout;
pub mod painting;
pub mod palette;
pub mod paper;
pub mod pen;
pub mod pigment;
pub mod sampler;
pub mod storage;
pub mod water;
pub mod wet_stroke;

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod guide;
#[cfg(target_arch = "wasm32")]
mod render;
#[cfg(target_arch = "wasm32")]
mod share;
