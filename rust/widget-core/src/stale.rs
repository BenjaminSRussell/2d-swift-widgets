//! Timeline reload + stale badge policy.

const MIN: f64 = 60_000.0;

pub fn reload_interval_ms(kind: &str) -> Option<f64> {
    match kind {
        "weather" => Some(5.0 * MIN),
        "stocks" => Some(MIN),
        "music" => Some(30_000.0),
        _ => None,
    }
}

pub fn stale_after_ms(kind: &str) -> Option<f64> {
    match kind {
        "weather" => Some(10.0 * MIN),
        "stocks" | "music" => Some(2.0 * MIN),
        _ => None,
    }
}

/// Never-succeeded feeds are stale; otherwise stale once strictly more than the limit has passed.
/// An unknown kind never goes stale after a success (the JS compared against `undefined`).
pub fn is_stale(kind: &str, last_ok_at: Option<f64>, now: f64) -> bool {
    match last_ok_at {
        None => true,
        Some(t) => stale_after_ms(kind).is_some_and(|limit| now - t > limit),
    }
}
