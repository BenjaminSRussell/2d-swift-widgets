//! Widget layout persistence and reorder logic (port of `src/layout/store.ts`).
//!
//! Storage is the caller's job: the TS version reads/writes `localStorage`
//! under `glass-engine.layout.v1`. Use [`STORAGE_KEY`] and pass the raw string
//! to [`load_layout`] / [`serialize_layout`].
//!
//! Deliberate difference from the TS port: `order` is an integer (`i64`), and
//! unknown widget ids are rejected by the type system rather than at runtime.

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const STORAGE_KEY: &str = "glass-engine.layout.v1";

/// Every widget the layout knows about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WidgetId {
    WeatherSmall,
    WeatherMedium,
    MusicSmall,
    MusicMedium,
    StocksSmall,
    StocksMedium,
}

impl WidgetId {
    pub const ALL: [WidgetId; 6] = [
        WidgetId::WeatherSmall,
        WidgetId::WeatherMedium,
        WidgetId::MusicSmall,
        WidgetId::MusicMedium,
        WidgetId::StocksSmall,
        WidgetId::StocksMedium,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutEntry {
    pub id: WidgetId,
    pub visible: bool,
    pub order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutState {
    pub version: u32,
    pub entries: Vec<LayoutEntry>,
}

/// Direction for [`move_entry`], matching the TS `-1 | 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LayoutError {
    #[error("invalid layout payload: {0}")]
    Parse(String),
    #[error("unsupported layout version {0}, expected 1")]
    Version(u32),
}

/// The default layout: every widget visible, in declaration order.
pub fn default_layout() -> LayoutState {
    LayoutState {
        version: 1,
        entries: WidgetId::ALL
            .iter()
            .enumerate()
            .map(|(i, id)| LayoutEntry {
                id: *id,
                visible: true,
                order: i as i64,
            })
            .collect(),
    }
}

pub fn serialize_layout(state: &LayoutState) -> Result<String, LayoutError> {
    serde_json::to_string(state).map_err(|e| LayoutError::Parse(e.to_string()))
}

pub fn deserialize_layout(raw: &str) -> Result<LayoutState, LayoutError> {
    let state: LayoutState =
        serde_json::from_str(raw).map_err(|e| LayoutError::Parse(e.to_string()))?;
    if state.version != 1 {
        return Err(LayoutError::Version(state.version));
    }
    Ok(state)
}

/// Load from the raw stored string. `None` or an invalid payload falls back to
/// the default layout, as the TS `loadLayout` does.
pub fn load_layout(raw: Option<&str>) -> LayoutState {
    match raw {
        None => default_layout(),
        Some(s) => deserialize_layout(s).unwrap_or_else(|_| default_layout()),
    }
}

pub fn export_layout_json(state: &LayoutState) -> Result<String, LayoutError> {
    serialize_layout(state)
}

pub fn import_layout_json(raw: &str) -> Result<LayoutState, LayoutError> {
    deserialize_layout(raw)
}

pub fn toggle_visible(state: &LayoutState, id: WidgetId) -> LayoutState {
    let mut next = state.clone();
    for e in next.entries.iter_mut().filter(|e| e.id == id) {
        e.visible = !e.visible;
    }
    next
}

/// Swap the order of `id` with its neighbour in the given direction. A no-op at
/// either end or when `id` is absent.
pub fn move_entry(state: &LayoutState, id: WidgetId, dir: Direction) -> LayoutState {
    let mut sorted: Vec<&LayoutEntry> = state.entries.iter().collect();
    sorted.sort_by_key(|e| e.order);
    let Some(idx) = sorted.iter().position(|e| e.id == id) else {
        return state.clone();
    };
    let j = match dir {
        Direction::Up if idx > 0 => idx - 1,
        Direction::Down if idx + 1 < sorted.len() => idx + 1,
        _ => return state.clone(),
    };
    let a_id = sorted[idx].id;
    let a_order = sorted[idx].order;
    let b_id = sorted[j].id;
    let b_order = sorted[j].order;

    let mut next = state.clone();
    for e in next.entries.iter_mut() {
        if e.id == a_id {
            e.order = b_order;
        } else if e.id == b_id {
            e.order = a_order;
        }
    }
    next
}

/// Visible entries in display order.
pub fn visible_ordered(state: &LayoutState) -> Vec<&LayoutEntry> {
    let mut out: Vec<&LayoutEntry> = state.entries.iter().filter(|e| e.visible).collect();
    out.sort_by_key(|e| e.order);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_round_trip() {
        let raw = serialize_layout(&default_layout()).unwrap();
        let back = deserialize_layout(&raw).unwrap();
        assert_eq!(back.version, 1);
        assert_eq!(back.entries.len(), WidgetId::ALL.len());
        assert_eq!(back, default_layout());
    }

    #[test]
    fn storage_wire_format_uses_kebab_ids() {
        let raw = serialize_layout(&default_layout()).unwrap();
        assert!(raw.contains(r#""id":"weather-small""#));
        assert!(raw.contains(r#""id":"stocks-medium""#));
    }

    #[test]
    fn toggle_then_import_export_round_trip() {
        let hidden = toggle_visible(&default_layout(), WidgetId::WeatherSmall);
        let entry = hidden
            .entries
            .iter()
            .find(|e| e.id == WidgetId::WeatherSmall)
            .unwrap();
        assert!(!entry.visible);
        let round = import_layout_json(&export_layout_json(&hidden).unwrap()).unwrap();
        assert_eq!(round, hidden);
    }

    #[test]
    fn rejects_wrong_version() {
        let raw = r#"{"version":2,"entries":[]}"#;
        assert_eq!(deserialize_layout(raw), Err(LayoutError::Version(2)));
    }

    #[test]
    fn rejects_unknown_widget_id() {
        let raw = r#"{"version":1,"entries":[{"id":"clock-small","visible":true,"order":0}]}"#;
        assert!(matches!(
            deserialize_layout(raw),
            Err(LayoutError::Parse(_))
        ));
    }

    #[test]
    fn rejects_non_boolean_visible() {
        let raw = r#"{"version":1,"entries":[{"id":"music-small","visible":"yes","order":0}]}"#;
        assert!(deserialize_layout(raw).is_err());
    }

    #[test]
    fn load_falls_back_to_default() {
        assert_eq!(load_layout(None), default_layout());
        assert_eq!(load_layout(Some("not json")), default_layout());
        assert_eq!(
            load_layout(Some(r#"{"version":9,"entries":[]}"#)),
            default_layout()
        );
    }

    #[test]
    fn move_up_and_down_swap_neighbours() {
        let s = default_layout();
        let moved = move_entry(&s, WidgetId::MusicSmall, Direction::Up);
        let order_of = |st: &LayoutState, id| st.entries.iter().find(|e| e.id == id).unwrap().order;
        assert_eq!(order_of(&moved, WidgetId::MusicSmall), 1);
        assert_eq!(order_of(&moved, WidgetId::WeatherMedium), 2);
        let back = move_entry(&moved, WidgetId::MusicSmall, Direction::Down);
        assert_eq!(back, s);
    }

    #[test]
    fn move_at_edges_is_noop() {
        let s = default_layout();
        assert_eq!(move_entry(&s, WidgetId::WeatherSmall, Direction::Up), s);
        assert_eq!(move_entry(&s, WidgetId::StocksMedium, Direction::Down), s);
    }

    #[test]
    fn visible_ordered_skips_hidden_and_sorts() {
        let s = toggle_visible(&default_layout(), WidgetId::MusicMedium);
        let s = move_entry(&s, WidgetId::StocksMedium, Direction::Up);
        let ids: Vec<WidgetId> = visible_ordered(&s).iter().map(|e| e.id).collect();
        assert_eq!(ids.len(), 5);
        assert!(!ids.contains(&WidgetId::MusicMedium));
        // StocksMedium swapped with StocksSmall, so it now sits just before it.
        assert_eq!(ids[3], WidgetId::StocksMedium);
        assert_eq!(ids[4], WidgetId::StocksSmall);
    }
}
