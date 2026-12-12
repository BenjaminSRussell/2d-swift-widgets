// Rust core (WASM) vs the original TypeScript (tests/legacy, copied verbatim from a pre-Rust commit).
import assert from "node:assert/strict";
import * as L from "./legacy/store.ts";
import * as LS from "./legacy/stale.ts";
import * as N from "../src/layout/store.ts";
import * as NS from "../src/feeds/stale.ts";

let seed = 12345;
const rnd = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 2 ** 32);
const pick = <T>(a: readonly T[]): T => a[Math.floor(rnd() * a.length)];
const ids = L.DEFAULT_LAYOUT.entries.map((e) => e.id);

// --- constants
assert.deepEqual(NS.RELOAD_INTERVAL_MS, LS.RELOAD_INTERVAL_MS);
assert.deepEqual(NS.STALE_AFTER_MS, LS.STALE_AFTER_MS);
assert.deepEqual(N.DEFAULT_LAYOUT, L.DEFAULT_LAYOUT);

// --- stale policy: random + exact boundaries
const kinds = ["weather", "stocks", "music"] as const;
let staleChecks = 0;
for (const k of kinds) {
  const t0 = 5_000_000;
  for (const d of [-1, 0, 1, LS.STALE_AFTER_MS[k] - 1, LS.STALE_AFTER_MS[k], LS.STALE_AFTER_MS[k] + 1]) {
    assert.equal(NS.isStale(k, t0, t0 + d), LS.isStale(k, t0, t0 + d), `${k} ${d}`);
    staleChecks++;
  }
  assert.equal(NS.isStale(k, null, t0), LS.isStale(k, null, t0));
  for (let i = 0; i < 500; i++) {
    const last = rnd() < 0.1 ? null : Math.floor(rnd() * 1e9);
    const now = Math.floor(rnd() * 1e9);
    assert.equal(NS.isStale(k, last, now), LS.isStale(k, last, now));
    staleChecks++;
  }
}

// --- layout: random valid states
const randomState = (): L.LayoutState => ({
  version: 1,
  entries: [...ids]
    .sort(() => rnd() - 0.5)
    .slice(0, 1 + Math.floor(rnd() * ids.length))
    .map((id) => ({
      id,
      visible: rnd() < 0.6,
      // small range forces ties; includes negatives and fractions
      order: pick([0, 1, 2, 3, 4, 5, -1, 2.5, 7]),
      ...(rnd() < 0.2 ? { note: "extra" } : {}),
    })) as L.LayoutEntry[],
});

let layoutChecks = 0;
for (let i = 0; i < 1500; i++) {
  const s = randomState();
  assert.deepEqual(N.deserializeLayout(L.serializeLayout(s)), L.deserializeLayout(L.serializeLayout(s)));
  assert.deepEqual(N.visibleOrdered(s), L.visibleOrdered(s), JSON.stringify(s));
  const id = pick(ids);
  assert.deepEqual(N.toggleVisible(s, id), L.toggleVisible(s, id));
  for (const dir of [-1, 1] as const) {
    assert.deepEqual(N.moveEntry(s, id, dir), L.moveEntry(s, id, dir), `${JSON.stringify(s)} ${id} ${dir}`);
  }
  layoutChecks++;
}

// repeated moves/toggles stay in lockstep
let a: L.LayoutState = L.DEFAULT_LAYOUT;
let b: N.LayoutState = N.DEFAULT_LAYOUT;
for (let i = 0; i < 300; i++) {
  const id = pick(ids);
  if (rnd() < 0.3) { a = L.toggleVisible(a, id); b = N.toggleVisible(b, id); }
  else { const d = rnd() < 0.5 ? -1 : 1; a = L.moveEntry(a, id, d); b = N.moveEntry(b, id, d); }
  assert.deepEqual(b, a);
}

// --- layout: invalid payloads must be rejected by both
const bad: unknown[] = [
  null, [], {}, "x", 5, { version: 2, entries: [] }, { version: 1 }, { version: 1, entries: {} },
  { version: 1, entries: [{ id: "clock", visible: true, order: 0 }] },
  { version: 1, entries: [{ id: "weather-small", visible: "yes", order: 0 }] },
  { version: 1, entries: [{ id: "weather-small", visible: true, order: "0" }] },
  { version: 1, entries: [{ id: "weather-small", visible: true }] },
  { version: 1, entries: [null] },
];
for (const raw of bad) {
  const text = JSON.stringify(raw);
  assert.throws(() => L.deserializeLayout(text), undefined, `legacy ${text}`);
  assert.throws(() => N.deserializeLayout(text), undefined, `rust ${text}`);
}
assert.throws(() => N.deserializeLayout("not json"));
assert.throws(() => L.deserializeLayout("not json"));

// storage round trip through the same API
const mem = new Map<string, string>();
const storage = { getItem: (k: string) => mem.get(k) ?? null, setItem: (k: string, v: string) => void mem.set(k, v) } as Storage;
const st = N.toggleVisible(N.DEFAULT_LAYOUT, "music-small");
N.saveLayout(st, storage);
assert.deepEqual(N.loadLayout(storage), st);
mem.set(N.STORAGE_KEY, "{garbage");
assert.deepEqual(N.loadLayout(storage), N.DEFAULT_LAYOUT);

console.log(`parity ok: ${layoutChecks} layout cases x4 ops, ${staleChecks} stale cases, ${bad.length + 1} invalid payloads`);
