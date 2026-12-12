# 2d-swift-widgets

## React + TypeScript + Vite

This template provides a minimal setup to get React working in Vite with HMR and some ESLint rules.

Currently, two official plugins are available:

- [@vitejs/plugin-react](https://github.com/vitejs/vite-plugin-react/blob/main/packages/plugin-react) uses [Babel](https://babeljs.io/) (or [oxc](https://oxc.rs) when used in [rolldown-vite](https://vite.dev/guide/rolldown)) for Fast Refresh
- [@vitejs/plugin-react-swc](https://github.com/vitejs/vite-plugin-react/blob/main/packages/plugin-react-swc) uses [SWC](https://swc.rs/) for Fast Refresh

## React Compiler

The React Compiler is not enabled on this template because of its impact on dev & build performances. To add it, see [this documentation](https://react.dev/learn/react-compiler/installation).

## Expanding the ESLint configuration

If you are developing a production application, we recommend updating the configuration to enable type-aware lint rules:

```js
export default defineConfig([
  globalIgnores(['dist']),
  {
    files: ['**/*.{ts,tsx}'],
    extends: [
      // Other configs...

      // Remove tseslint.configs.recommended and replace with this
      tseslint.configs.recommendedTypeChecked,
      // Alternatively, use this for stricter rules
      tseslint.configs.strictTypeChecked,
      // Optionally, add this for stylistic rules
      tseslint.configs.stylisticTypeChecked,

      // Other configs...
    ],
    languageOptions: {
      parserOptions: {
        project: ['./tsconfig.node.json', './tsconfig.app.json'],
        tsconfigRootDir: import.meta.dirname,
      },
      // other options...
    },
  },
])
```

You can also install [eslint-plugin-react-x](https://github.com/Rel1cx/eslint-react/tree/main/packages/plugins/eslint-plugin-react-x) and [eslint-plugin-react-dom](https://github.com/Rel1cx/eslint-react/tree/main/packages/plugins/eslint-plugin-react-dom) for React-specific lint rules:

```js
// eslint.config.js
import reactX from 'eslint-plugin-react-x'
import reactDom from 'eslint-plugin-react-dom'

export default defineConfig([
  globalIgnores(['dist']),
  {
    files: ['**/*.{ts,tsx}'],
    extends: [
      // Other configs...
      // Enable lint rules for React
      reactX.configs['recommended-typescript'],
      // Enable lint rules for React DOM
      reactDom.configs.recommended,
    ],
    languageOptions: {
      parserOptions: {
        project: ['./tsconfig.node.json', './tsconfig.app.json'],
        tsconfigRootDir: import.meta.dirname,
      },
      // other options...
    },
  },
])
```

## Accessibility

- Skip link jumps to `#widget-grid`.
- Each `ElasticWrapper` is keyboard-focusable with a visible focus ring.
- `prefers-reduced-motion: reduce` disables drag bounce / spring deformation (static shell).


## Layout persistence (#6)

Widget visibility and order persist in `localStorage` (`glass-engine.layout.v1`). Use Export/Import JSON in the Layout controls. Run `npm run test:layout` for serialize round-trip.


## Widget feed contract (#5)

See [docs/schema/widget-feeds.md](docs/schema/widget-feeds.md) and outline Blueprint. Widgets load `/api/widget/{kind}` with fixture fallback under `public/fixtures/`.


## Feed reload + stale badge (#8)

Per-feed reload intervals and stale-after thresholds live in `src/feeds/stale.ts`. Widgets show a **Stale** badge when the last successful refresh exceeds the threshold (`prefers-reduced-motion` disables pulse). `npm run test:stale`.

## Rust core (WASM)

The layout store (validation, toggle, reorder, visible ordering) and the feed reload/stale policy run in Rust
(`rust/widget-core`), compiled to WebAssembly with `wasm-pack` and loaded by `src/core/wasm.ts`.
`src/layout/store.ts` and `src/feeds/stale.ts` keep their original API.

```bash
npm ci
npm run build:wasm   # wasm-pack -> src/wasm (git-ignored)
npm test             # unit tests + tests/parity.test.ts (Rust vs the original TS in tests/legacy/)
npm run build        # wasm + tsc + vite
cd rust/widget-core && cargo test
```
Known differences: error messages for invalid layout JSON differ from the old `throw new Error(...)` text;
numbers outside the f64 range (`1e400`) are rejected at parse time instead of becoming `Infinity`.
