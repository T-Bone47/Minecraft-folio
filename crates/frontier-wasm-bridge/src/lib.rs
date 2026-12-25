use wasm_bindgen::prelude::*;

pub mod part1_exports;
pub mod part2_exports;

#[wasm_bindgen]
pub fn frontier_bridge_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[wasm_bindgen]
pub fn frontier_world_summary() -> String {
    frontier_core::summary_banner()
}
