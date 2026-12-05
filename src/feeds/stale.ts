/** Timeline reload + stale badge policy (#8). The policy lives in Rust (rust/widget-core/src/stale.rs). */
import { feed_is_stale, feed_reload_interval_ms, feed_stale_after_ms } from "../core/wasm.ts";

export type FeedKind = "weather" | "stocks" | "music";

const KINDS: FeedKind[] = ["weather", "stocks", "music"];

const table = (f: (kind: string) => number | undefined) =>
  Object.fromEntries(KINDS.map((k) => [k, f(k)])) as Record<FeedKind, number>;

/** Reload interval ms per feed. */
export const RELOAD_INTERVAL_MS: Record<FeedKind, number> = table(feed_reload_interval_ms);

/** Consider stale after this many ms without a successful refresh. */
export const STALE_AFTER_MS: Record<FeedKind, number> = table(feed_stale_after_ms);

export function isStale(
  kind: FeedKind,
  lastOkAt: number | null,
  now: number = Date.now(),
): boolean {
  return feed_is_stale(kind, lastOkAt ?? undefined, now);
}
