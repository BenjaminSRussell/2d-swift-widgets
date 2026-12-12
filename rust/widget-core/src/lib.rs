//! Logic behind the widget dashboard: layout persistence/ordering (`src/layout/store.ts`) and the
//! reload/stale policy (`src/feeds/stale.ts`). Exposed to the browser through wasm-bindgen.
//! Layout state crosses the boundary as JSON text; entries stay `serde_json::Value`s so unknown
//! fields survive a round trip exactly like they did with the original plain JS objects.
pub mod layout;
pub mod stale;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn layout_deserialize(raw: &str) -> Result<String, String> {
    layout::deserialize(raw)
}

#[wasm_bindgen]
pub fn layout_toggle_visible(state: &str, id: &str) -> Result<String, String> {
    layout::toggle_visible(state, id)
}

#[wasm_bindgen]
pub fn layout_move_entry(state: &str, id: &str, dir: i32) -> Result<String, String> {
    layout::move_entry(state, id, dir)
}

/// JSON array of the visible entries, ordered by `order`.
#[wasm_bindgen]
pub fn layout_visible_ordered(state: &str) -> Result<String, String> {
    layout::visible_ordered(state)
}

#[wasm_bindgen]
pub fn layout_default() -> String {
    layout::default_layout()
}

#[wasm_bindgen]
pub fn feed_reload_interval_ms(kind: &str) -> Option<f64> {
    stale::reload_interval_ms(kind)
}

#[wasm_bindgen]
pub fn feed_stale_after_ms(kind: &str) -> Option<f64> {
    stale::stale_after_ms(kind)
}

/// `last_ok_at` is `undefined`/`null` when the feed never succeeded.
#[wasm_bindgen]
pub fn feed_is_stale(kind: &str, last_ok_at: Option<f64>, now: f64) -> bool {
    stale::is_stale(kind, last_ok_at, now)
}
