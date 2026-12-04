# Rust migration plan

## Current stack

- **Web UI:** React 19 + TypeScript + Vite, Tailwind CSS 4, framer-motion. Widgets are `GlassPane` / `ElasticWrapper` components under `src/components/`.
- **Pure logic (TypeScript):** feed payload types (`src/types/widgetData.ts`), reload and stale policy (`src/feeds/stale.ts`), layout persistence and reorder (`src/layout/store.ts`). Tested with Node's `assert` through `tsx`.
- **Native twin:** Swift Codable payloads in `swift/WidgetDataContracts`, mirroring the TS types for WidgetKit.
- **Docs and design:** `docs/schema/widget-feeds.md`, an `outline/` blueprint in Markdown, and fixtures in `public/fixtures/`.

Repo mix at the time of conversion: about 8 TSX, 8 TS, 3 JS, 1 Swift, and 18 Markdown files.

## What converts to Rust, and why

The shared contract and its policy logic have three implementations (TS, Swift, and the layout store). Rust gives one core that other targets can link to.

| Piece | Source | Rust module | Why |
|---|---|---|---|
| Feed payloads | `src/types/widgetData.ts`, `swift/.../WidgetPayloads.swift` | `rust/src/feeds.rs` | Serde gives one typed source of truth for the JSON wire format. Tests parse the repo's own fixtures. |
| Reload and stale policy | `src/feeds/stale.ts` | `rust/src/stale.rs` | Pure function. Time is passed in, so it is deterministic. |
| Layout store | `src/layout/store.ts` | `rust/src/layout.rs` | Pure state transforms plus validation. Invalid payloads fall back to the default, as the TS code does. |

Phase 1 is the first two and the logic in the third. Storage stays with the caller.

## What stays, and why

- **React and Tailwind UI.** Rust has no mature drop-in for this DOM and animation layer. Rewriting it would lose the glass and elastic effects for no gain.
- **Swift WidgetKit views.** WidgetKit is Swift-only. Rust should supply data and logic to the Swift code, not replace it.
- **Vite build and Node tooling.** Stays as is for the web app.
- **Markdown outline.** Documentation, not code.

## Crate choices

- `serde` with `derive`, and `serde_json`: wire format and tagged union (`#[serde(tag = "kind")]`).
- `thiserror`: typed errors for layout parsing and versioning.
- Test fixtures are loaded with `include_str!` from `public/fixtures/`, so the Rust tests read the same files the web app uses.

No async runtime or HTTP client is needed yet. The `/api/widget/{kind}` endpoints are not in this repo.

## Phased plan

- **Phase 1 (this branch):** `rust/` crate `widget-core` with feed payloads, stale policy, and layout store. 23 unit tests, all passing. Uses the existing TS and Swift code unchanged.
- **Phase 2:** Generate the Swift Codable types from the Rust schema (or a shared JSON Schema), so the Swift and Rust contracts cannot drift. Add a cross-language check that the TS, Swift, and Rust fixtures agree.
- **Phase 3:** Expose `widget-core` to the web app as WASM (`wasm-bindgen`), replacing `stale.ts` and `store.ts` behind the same function names. Verify with the existing `npm run test:stale` and `npm run test:layout` scripts.
- **Phase 4:** Expose the same core to Swift through UniFFI, for the WidgetKit extension to use the stale policy directly.
- **Phase 5:** Add a Rust feed server, using `axum` for `/api/widget/{kind}`, if the backend is built.

## Build and test

```sh
cd rust
cargo build
cargo test          # 23 unit tests
cargo fmt --check
cargo clippy --all-targets
```

Existing web checks are unchanged: `npm run test:layout`, `npm run test:stale`, `npm run build`.

## Risks

- **Contract drift.** Three copies of the payload shape exist. Until Phase 2 is done, a field change must be made in all three places. The Rust fixture tests only catch drift against the shared fixtures.
- **Integer order.** The Rust layout uses `i64` for `order`. The TS type accepts any number, so a hand-edited `localStorage` value such as `1.5` loads in TS but is rejected by Rust. This is intentional, but it is a behavior difference.
- **Numeric fidelity.** Rust uses `f64` for prices and temperatures, matching JavaScript numbers. Swift's `Double` is the same.
- **Time source.** The stale check takes `now` as a parameter. Callers must pass epoch milliseconds from the same clock that wrote `last_ok_at`.
- **Build cost.** Adding a Rust toolchain to the web workflow is a new requirement. Keep it optional until WASM (Phase 3) is in use.
