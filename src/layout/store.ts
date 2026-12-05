/** Widget layout persistence (#6). Validation and ordering live in Rust (rust/widget-core/src/layout.rs);
 * state crosses the WASM boundary as JSON. */
import {
  layout_deserialize,
  layout_move_entry,
  layout_toggle_visible,
  layout_visible_ordered,
} from "../core/wasm.ts";

export type WidgetId =
  | "weather-small"
  | "weather-medium"
  | "music-small"
  | "music-medium"
  | "stocks-small"
  | "stocks-medium";

export interface LayoutEntry {
  id: WidgetId;
  visible: boolean;
  order: number;
}

export interface LayoutState {
  version: 1;
  entries: LayoutEntry[];
}

export const DEFAULT_LAYOUT: LayoutState = {
  version: 1,
  entries: [
    { id: "weather-small", visible: true, order: 0 },
    { id: "weather-medium", visible: true, order: 1 },
    { id: "music-small", visible: true, order: 2 },
    { id: "music-medium", visible: true, order: 3 },
    { id: "stocks-small", visible: true, order: 4 },
    { id: "stocks-medium", visible: true, order: 5 },
  ],
};

export const STORAGE_KEY = "glass-engine.layout.v1";

export function serializeLayout(state: LayoutState): string {
  return JSON.stringify(state);
}

export function deserializeLayout(raw: string): LayoutState {
  try {
    return JSON.parse(layout_deserialize(raw)) as LayoutState;
  } catch (e) {
    throw e instanceof Error ? e : new Error(String(e));
  }
}

export function loadLayout(storage: Storage = localStorage): LayoutState {
  try {
    const raw = storage.getItem(STORAGE_KEY);
    if (!raw) return structuredClone(DEFAULT_LAYOUT);
    return deserializeLayout(raw);
  } catch {
    return structuredClone(DEFAULT_LAYOUT);
  }
}

export function saveLayout(state: LayoutState, storage: Storage = localStorage): void {
  storage.setItem(STORAGE_KEY, serializeLayout(state));
}

export function exportLayoutJson(state: LayoutState): string {
  return serializeLayout(state);
}

export function importLayoutJson(raw: string): LayoutState {
  return deserializeLayout(raw);
}

const call = <T>(f: () => string): T => {
  try {
    return JSON.parse(f()) as T;
  } catch (e) {
    throw e instanceof Error ? e : new Error(String(e));
  }
};

export function toggleVisible(state: LayoutState, id: WidgetId): LayoutState {
  return call(() => layout_toggle_visible(serializeLayout(state), id));
}

export function moveEntry(state: LayoutState, id: WidgetId, dir: -1 | 1): LayoutState {
  return call(() => layout_move_entry(serializeLayout(state), id, dir));
}

export function visibleOrdered(state: LayoutState): LayoutEntry[] {
  return call(() => layout_visible_ordered(serializeLayout(state)));
}
