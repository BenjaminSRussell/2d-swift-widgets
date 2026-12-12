//! Widget layout persistence and ordering.
use serde_json::{Value, json};

const IDS: [&str; 6] = [
    "weather-small",
    "weather-medium",
    "music-small",
    "music-medium",
    "stocks-small",
    "stocks-medium",
];

pub fn default_layout() -> String {
    let entries: Vec<Value> = IDS
        .iter()
        .enumerate()
        .map(|(i, id)| json!({ "id": id, "visible": true, "order": i }))
        .collect();
    json!({ "version": 1, "entries": entries }).to_string()
}

fn parse(raw: &str) -> Result<Value, String> {
    serde_json::from_str(raw).map_err(|e| format!("invalid layout json: {e}"))
}

fn order_of(e: &Value) -> f64 {
    e.get("order").and_then(Value::as_f64).unwrap_or(f64::NAN)
}

fn id_of(e: &Value) -> &str {
    e.get("id").and_then(Value::as_str).unwrap_or("")
}

/// Validates `{version: 1, entries: [{id, visible, order}, ...]}`; returns the input unchanged
/// (unknown fields kept) or an error.
pub fn deserialize(raw: &str) -> Result<String, String> {
    let v = parse(raw)?;
    validate(&v)?;
    Ok(v.to_string())
}

fn validate(v: &Value) -> Result<(), String> {
    let ok_version = v.get("version").and_then(Value::as_i64) == Some(1)
        || v.get("version").and_then(Value::as_f64) == Some(1.0);
    let entries = v.get("entries").and_then(Value::as_array);
    let Some(entries) = entries.filter(|_| ok_version) else {
        return Err("invalid layout payload".into());
    };
    for e in entries {
        let id_ok = e
            .get("id")
            .and_then(Value::as_str)
            .is_some_and(|s| IDS.contains(&s));
        let vis_ok = e.get("visible").is_some_and(Value::is_boolean);
        let ord_ok = e.get("order").is_some_and(Value::is_number);
        if !(id_ok && vis_ok && ord_ok) {
            return Err(format!("invalid entry {e}"));
        }
    }
    Ok(())
}

fn entries_mut(v: &mut Value) -> Result<&mut Vec<Value>, String> {
    v.get_mut("entries")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| "invalid layout payload".to_string())
}

pub fn toggle_visible(state: &str, id: &str) -> Result<String, String> {
    let mut v = parse(state)?;
    for e in entries_mut(&mut v)? {
        if id_of(e) == id {
            let cur = e.get("visible").and_then(Value::as_bool).unwrap_or(false);
            e["visible"] = Value::Bool(!cur);
        }
    }
    Ok(v.to_string())
}

/// Swaps the `order` values of the entry and its neighbour in `order`-sorted sequence.
/// Out-of-range moves and unknown ids return the state untouched.
pub fn move_entry(state: &str, id: &str, dir: i32) -> Result<String, String> {
    let mut v = parse(state)?;
    let entries = entries_mut(&mut v)?;
    let mut sorted: Vec<usize> = (0..entries.len()).collect();
    sorted.sort_by(|&a, &b| order_of(&entries[a]).total_cmp(&order_of(&entries[b])));
    let Some(pos) = sorted.iter().position(|&i| id_of(&entries[i]) == id) else {
        return Ok(state.to_string());
    };
    let j = pos as i64 + i64::from(dir);
    if j < 0 || j >= sorted.len() as i64 {
        return Ok(state.to_string());
    }
    let (a, b) = (sorted[pos], sorted[j as usize]);
    let (oa, ob) = (entries[a]["order"].clone(), entries[b]["order"].clone());
    entries[a]["order"] = ob;
    entries[b]["order"] = oa;
    Ok(v.to_string())
}

pub fn visible_ordered(state: &str) -> Result<String, String> {
    let mut v = parse(state)?;
    let mut vis: Vec<Value> = entries_mut(&mut v)?
        .iter()
        .filter(|e| e.get("visible").and_then(Value::as_bool).unwrap_or(false))
        .cloned()
        .collect();
    vis.sort_by(|a, b| order_of(a).total_cmp(&order_of(b)));
    Ok(Value::Array(vis).to_string())
}
