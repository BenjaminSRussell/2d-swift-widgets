/**
 * Loads the Rust core (rust/widget-core, built by `npm run build:wasm` into src/wasm/).
 * Browser: fetched as a Vite asset. Node (tests): read from disk. Top-level await keeps the
 * synchronous call sites (stale.ts / store.ts) unchanged.
 */
import init, { initSync } from "../wasm/widget_core.js";

if (typeof window === "undefined") {
  const { readFileSync } = await import("node:fs");
  const { fileURLToPath } = await import("node:url");
  initSync({
    module: readFileSync(fileURLToPath(new URL("../wasm/widget_core_bg.wasm", import.meta.url))),
  });
} else {
  await init({ module_or_path: new URL("../wasm/widget_core_bg.wasm", import.meta.url) });
}

export * from "../wasm/widget_core.js";
