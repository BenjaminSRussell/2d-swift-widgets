//! Rust port of the core widget logic in this repo.
//!
//! - [`feeds`]: the shared JSON payload contract (`src/types/widgetData.ts`,
//!   `swift/WidgetDataContracts`).
//! - [`stale`]: reload interval and stale-badge policy (`src/feeds/stale.ts`).
//! - [`layout`]: layout persistence and reorder logic (`src/layout/store.ts`).

pub mod feeds;
pub mod layout;
pub mod stale;

pub use feeds::{MusicPayload, StockQuote, StocksPayload, WeatherPayload, WidgetPayload};
pub use layout::{LayoutEntry, LayoutError, LayoutState, WidgetId};
pub use stale::FeedKind;
