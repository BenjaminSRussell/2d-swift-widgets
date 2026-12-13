// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen } from '@testing-library/react';
import { StocksWidget } from '../src/components/widgets/StocksWidget';

// The stale policy lives in the Rust/wasm core, which jsdom cannot fetch; stub it.
vi.mock('../src/feeds/stale', () => ({
    RELOAD_INTERVAL_MS: { weather: 60_000, stocks: 60_000, music: 60_000 },
    isStale: () => false,
}));

const feed = {
    kind: 'stocks',
    as_of: '2026-12-13T16:00:00-05:00',
    quotes: [{ symbol: 'MSFT', price: 415.2, change_pct: -0.3 }],
    sparkline: [100, 99, 101, 98, 97],
};

beforeEach(() => {
    // jsdom has no canvas; the widget skips drawing when there is no context.
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
});

describe('StocksWidget', () => {
    it('renders the symbol, price and change from the fetched feed', async () => {
        vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify(feed), { status: 200 })));
        render(<StocksWidget />);
        expect(await screen.findByText('MSFT')).toBeTruthy();
        expect(screen.getByText('$415.20')).toBeTruthy();
        expect(screen.getByText('-0.30%')).toBeTruthy();
        expect(screen.queryByText('AAPL')).toBeNull();
        expect(screen.queryByText('$182.45')).toBeNull();
    });

    it('shows the fallback quote when the fetch errors', async () => {
        vi.stubGlobal('fetch', vi.fn(async () => { throw new Error('network down'); }));
        render(<StocksWidget />);
        expect(await screen.findByText('AAPL')).toBeTruthy();
        expect(screen.getByText('$182.45')).toBeTruthy();
        expect(screen.getByText('+1.24%')).toBeTruthy();
    });
});
