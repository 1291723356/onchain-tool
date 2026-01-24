//! 链上神器 - Leptos 前端
//!
//! 智能链上分析工具的 WebAssembly 前端应用

pub mod api;
pub mod app;
pub mod components;
pub mod hooks;
pub mod pages;
pub mod state;
pub mod utils;

use wasm_bindgen::prelude::*;

/// WASM 入口点
#[wasm_bindgen(start)]
pub fn main() {
    // 设置 panic hook 以便在控制台显示更好的错误信息
    console_error_panic_hook::set_once();

    // 挂载应用
    leptos::mount_to_body(app::App);
}
