use serde_json::{Value, json};
use widget_core::{layout, stale};

fn orders(state: &str) -> Vec<(String, i64)> {
    let v: Value = serde_json::from_str(state).unwrap();
    v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["id"].as_str().unwrap().to_string(),
                e["order"].as_i64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn stale_policy_boundaries() {
    let t0 = 1_000_000.0;
    assert!(stale::is_stale("weather", None, t0));
    assert!(!stale::is_stale("weather", Some(t0), t0 + 1000.0));
    assert!(!stale::is_stale("weather", Some(t0), t0 + 600_000.0)); // exactly the limit is fresh
    assert!(stale::is_stale("weather", Some(t0), t0 + 600_001.0));
    assert!(!stale::is_stale("stocks", Some(t0), t0 + 120_000.0));
    assert!(stale::is_stale("music", Some(t0), t0 + 120_001.0));
    assert!(!stale::is_stale("nope", Some(t0), t0 + 1e12)); // unknown kind: JS compared with undefined
    assert!(stale::is_stale("nope", None, t0));
}

#[test]
fn intervals_match_spec() {
    assert_eq!(stale::reload_interval_ms("weather"), Some(300_000.0));
    assert_eq!(stale::reload_interval_ms("stocks"), Some(60_000.0));
    assert_eq!(stale::reload_interval_ms("music"), Some(30_000.0));
    assert_eq!(stale::stale_after_ms("weather"), Some(600_000.0));
    assert_eq!(stale::stale_after_ms("music"), Some(120_000.0));
    assert_eq!(stale::reload_interval_ms("x"), None);
}

#[test]
fn default_layout_roundtrips() {
    let d = layout::default_layout();
    assert_eq!(layout::deserialize(&d).unwrap(), d);
    assert_eq!(orders(&d)[3], ("music-medium".to_string(), 3));
}

#[test]
fn deserialize_rejects_bad_payloads() {
    for bad in [
        "null",
        "[]",
        "{}",
        r#"{"version":2,"entries":[]}"#,
        r#"{"version":1}"#,
        r#"{"version":1,"entries":{}}"#,
        r#"{"version":1,"entries":[{"id":"clock","visible":true,"order":0}]}"#,
        r#"{"version":1,"entries":[{"id":"weather-small","visible":"yes","order":0}]}"#,
        r#"{"version":1,"entries":[{"id":"weather-small","visible":true,"order":"0"}]}"#,
        r#"{"version":1,"entries":[null]}"#,
        "not json",
    ] {
        assert!(layout::deserialize(bad).is_err(), "{bad}");
    }
    let ok = r#"{"version":1,"extra":7,"entries":[{"id":"weather-small","visible":false,"order":2.5,"note":"x"}]}"#;
    let out: Value = serde_json::from_str(&layout::deserialize(ok).unwrap()).unwrap();
    assert_eq!(out, serde_json::from_str::<Value>(ok).unwrap()); // unknown fields preserved
}

#[test]
fn toggle_and_move() {
    let d = layout::default_layout();
    let t: Value =
        serde_json::from_str(&layout::toggle_visible(&d, "weather-small").unwrap()).unwrap();
    assert_eq!(t["entries"][0]["visible"], json!(false));
    assert_eq!(t["entries"][1]["visible"], json!(true));
    // move music-small (order 2) up: swaps with weather-medium (order 1)
    let m = layout::move_entry(&d, "music-small", -1).unwrap();
    assert_eq!(orders(&m)[1], ("weather-medium".to_string(), 2));
    assert_eq!(orders(&m)[2], ("music-small".to_string(), 1));
    // edges and unknown ids are no-ops
    assert_eq!(layout::move_entry(&d, "weather-small", -1).unwrap(), d);
    assert_eq!(layout::move_entry(&d, "stocks-medium", 1).unwrap(), d);
    assert_eq!(layout::move_entry(&d, "ghost", 1).unwrap(), d);
}

#[test]
fn visible_ordered_filters_and_sorts() {
    let d = layout::default_layout();
    let d = layout::toggle_visible(&d, "music-small").unwrap();
    let d = layout::move_entry(&d, "stocks-medium", -1).unwrap(); // swaps with stocks-small
    let v: Vec<Value> = serde_json::from_str(&layout::visible_ordered(&d).unwrap()).unwrap();
    let ids: Vec<&str> = v.iter().map(|e| e["id"].as_str().unwrap()).collect();
    assert_eq!(
        ids,
        [
            "weather-small",
            "weather-medium",
            "music-medium",
            "stocks-medium",
            "stocks-small"
        ]
    );
}
