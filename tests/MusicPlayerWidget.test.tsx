// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, waitFor } from '@testing-library/react';
import { MusicPlayerWidget } from '../src/components/widgets/MusicPlayerWidget';

// The stale policy lives in the Rust/wasm core, which jsdom cannot fetch; stub it.
vi.mock('../src/feeds/stale', () => ({
    RELOAD_INTERVAL_MS: { weather: 60_000, stocks: 60_000, music: 60_000 },
    isStale: () => false,
}));

function feed(position_sec: number, duration_sec: number) {
    return {
        kind: 'music',
        title: 'Song',
        artist: 'Artist',
        duration_sec,
        position_sec,
    };
}

function barWidth(container: HTMLElement): string {
    const bar = container.querySelector<HTMLElement>('.bg-white\\/90');
    return bar?.style.width ?? '';
}

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
});

describe('MusicPlayerWidget', () => {
    it("starts the progress bar at the feed's position, not the 36 s placeholder", async () => {
        vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify(feed(90, 120)), { status: 200 })));
        const { container } = render(<MusicPlayerWidget size="medium" />);
        // 90 / 120 = 75 % (plus at most a second or two of simulated playback).
        await waitFor(() => {
            const pct = parseFloat(barWidth(container));
            expect(pct).toBeGreaterThanOrEqual(74);
            expect(pct).toBeLessThan(80);
        }, { timeout: 3000 });
    });

    it('never asks for a NaN or Infinity width when the feed reports a zero duration', async () => {
        vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify(feed(0, 0)), { status: 200 })));
        const fetchSpy = vi.mocked(fetch);
        // framer-motion keeps the last good width and warns instead of rendering a
        // non-finite one, so the warning is what shows the bad value.
        const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
        const error = vi.spyOn(console, 'error').mockImplementation(() => {});
        const { container } = render(<MusicPlayerWidget size="medium" />);
        await waitFor(() => expect(fetchSpy).toHaveBeenCalled());
        // Let the feed land and one simulated playback tick (1 s) run.
        await new Promise((r) => setTimeout(r, 1500));
        const logged = [...warn.mock.calls, ...error.mock.calls].flat().map(String).join('\n');
        expect(logged).not.toMatch(/NaN%|Infinity%/);
        expect(barWidth(container)).toMatch(/^\d+(\.\d+)?%$/);
    });
});
