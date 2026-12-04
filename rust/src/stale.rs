//! Reload interval and stale-badge policy (port of `src/feeds/stale.ts`).
//!
//! Times are epoch milliseconds, passed in explicitly so the policy stays pure
//! and testable (the TS version defaults `now` to `Date.now()`).

/// Feed kinds with a reload/stale policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FeedKind {
    Weather,
    Stocks,
    Music,
}

/// Reload interval in milliseconds per feed.
pub const fn reload_interval_ms(kind: FeedKind) -> u64 {
    match kind {
        FeedKind::Weather => 5 * 60_000,
        FeedKind::Stocks => 60_000,
        FeedKind::Music => 30_000,
    }
}

/// Consider a feed stale after this many ms without a successful refresh.
pub const fn stale_after_ms(kind: FeedKind) -> u64 {
    match kind {
        FeedKind::Weather => 10 * 60_000,
        FeedKind::Stocks => 2 * 60_000,
        FeedKind::Music => 2 * 60_000,
    }
}

/// True when there has never been a successful refresh, or the last one is
/// older than [`stale_after_ms`]. A `last_ok_at` in the future counts as fresh.
pub fn is_stale(kind: FeedKind, last_ok_at: Option<u64>, now: u64) -> bool {
    match last_ok_at {
        None => true,
        Some(ok) => now.saturating_sub(ok) > stale_after_ms(kind),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: u64 = 1_000_000;

    #[test]
    fn never_refreshed_is_stale() {
        assert!(is_stale(FeedKind::Weather, None, T0));
    }

    #[test]
    fn recent_refresh_is_fresh() {
        assert!(!is_stale(FeedKind::Weather, Some(T0), T0 + 1000));
    }

    #[test]
    fn just_past_threshold_is_stale() {
        let limit = stale_after_ms(FeedKind::Weather);
        assert!(!is_stale(FeedKind::Weather, Some(T0), T0 + limit));
        assert!(is_stale(FeedKind::Weather, Some(T0), T0 + limit + 1));
    }

    #[test]
    fn future_last_ok_is_not_stale() {
        assert!(!is_stale(FeedKind::Stocks, Some(T0 + 10), T0));
    }

    #[test]
    fn policy_values_match_typescript() {
        assert_eq!(reload_interval_ms(FeedKind::Weather), 300_000);
        assert_eq!(reload_interval_ms(FeedKind::Stocks), 60_000);
        assert_eq!(reload_interval_ms(FeedKind::Music), 30_000);
        assert_eq!(stale_after_ms(FeedKind::Weather), 600_000);
        assert_eq!(stale_after_ms(FeedKind::Stocks), 120_000);
        assert_eq!(stale_after_ms(FeedKind::Music), 120_000);
    }

    #[test]
    fn stale_after_is_at_least_reload_interval() {
        for kind in [FeedKind::Weather, FeedKind::Stocks, FeedKind::Music] {
            assert!(stale_after_ms(kind) >= reload_interval_ms(kind));
        }
    }
}
