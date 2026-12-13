import { useRef, useEffect } from 'react';
import { GlassPane } from '../core/GlassPane';
import { ArrowUpRight, ArrowDownRight, TrendingUp, DollarSign } from 'lucide-react';
import type { WidgetSize } from '../../types/widget';
import clsx from 'clsx';
import { useWidgetFeed } from '../../hooks/useWidgetFeed';
import type { StockQuote, StocksPayload } from '../../types/widgetData';
import { StaleBadge } from '../core/StaleBadge';

// Shown only when the feed errors or returns unusable data.
const FALLBACK_QUOTE: StockQuote = { symbol: 'AAPL', price: 182.45, change_pct: 1.24 };
const FALLBACK_SERIES = [50, 46, 55, 52, 60, 58, 66, 63, 71, 74];

const isUsableQuote = (q: StockQuote | undefined): q is StockQuote =>
    !!q && typeof q.symbol === 'string' && q.symbol.length > 0 &&
    Number.isFinite(q.price) && Number.isFinite(q.change_pct);

interface StocksWidgetProps {
    size?: WidgetSize;
}

export const StocksWidget = ({ size = 'small' }: StocksWidgetProps) => {
    const { data: feed, loading, stale } = useWidgetFeed<StocksPayload>('stocks');
    const canvasRef = useRef<HTMLCanvasElement>(null);

    const feedQuote = feed?.quotes?.[0];
    const usable = isUsableQuote(feedQuote);
    // While the first fetch is in flight there is nothing to show yet.
    const quote: StockQuote | null = usable ? feedQuote : (loading && !feed ? null : FALLBACK_QUOTE);
    const feedSeries = feed?.sparkline?.filter(Number.isFinite);
    const series = usable && feedSeries && feedSeries.length >= 2 ? feedSeries : FALLBACK_SERIES;
    const up = (quote?.change_pct ?? 0) >= 0;
    const seriesKey = series.join(',');

    // Dynamic dimensions based on size (could be more robust with ResizeObserver, but fixed checks work for this strict system)
    const isMedium = size === 'medium';
    // Small: 155 wide, Medium: 329 wide.
    // We'll set canvas width internally.
    const canvasWidth = isMedium ? 450 : 256; // logical width for data density
    const canvasHeight = 140;

    useEffect(() => {
        const canvas = canvasRef.current;
        if (!canvas) return;
        const ctx = canvas.getContext('2d');
        if (!ctx) return;

        // High DPI fix
        const dpr = window.devicePixelRatio || 1;

        // CSS Display dimensions
        // Small is ~256px logical internal coordinate space scaled down?
        // Actually, let's keep the coordinate space matching the CSS pixel ratio or fixed logic
        // We will just draw to the canvas size.

        canvas.width = canvasWidth * dpr;
        canvas.height = canvasHeight * dpr;
        canvas.style.width = `100%`; // let CSS handle the width
        canvas.style.height = `${canvasHeight}px`;
        ctx.scale(dpr, dpr);

        // Deterministic chart drawn once from the series (feed sparkline or fallback)
        const points = seriesKey.split(',').map(Number);
        const numPoints = points.length;

        // Helper to calculate Y position with vertical padding, scaled to the series range
        const innerMargin = 8;
        const minPoint = Math.min(...points);
        const maxPoint = Math.max(...points);
        const range = maxPoint - minPoint || 1;
        const calculateY = (point: number) => {
            return innerMargin + ((canvasHeight - 2 * innerMargin) * (1 - (point - minPoint) / range));
        };

        const color = up ? '34, 197, 94' : '239, 68, 68'; // Green 500 / Red 500

        {
            ctx.clearRect(0, 0, canvasWidth, canvasHeight);

            // Gradient for fill
            const gradient = ctx.createLinearGradient(0, 0, 0, canvasHeight);
            gradient.addColorStop(0, `rgba(${color}, 0.4)`);
            gradient.addColorStop(1, `rgba(${color}, 0.0)`);

            // Draw Path
            ctx.beginPath();
            const stepX = canvasWidth / (numPoints - 1);

            // Move to first point
            ctx.moveTo(0, calculateY(points[0]));

            // CurveTo for smooth lines
            for (let i = 0; i < points.length - 1; i++) {
                const xMid = (i * stepX + (i + 1) * stepX) / 2;
                const yMid = (calculateY(points[i]) + calculateY(points[i + 1])) / 2;
                ctx.quadraticCurveTo(i * stepX, calculateY(points[i]), xMid, yMid);
            }
            // Connect last point
            ctx.lineTo(canvasWidth, calculateY(points[points.length - 1]));

            // Close path for fill
            ctx.lineTo(canvasWidth, canvasHeight);
            ctx.lineTo(0, canvasHeight);
            ctx.fillStyle = gradient;
            ctx.fill();

            // Stroke on top
            ctx.beginPath();
            ctx.moveTo(0, calculateY(points[0]));
            for (let i = 0; i < points.length - 1; i++) {
                const xMid = (i * stepX + (i + 1) * stepX) / 2;
                const yMid = (calculateY(points[i]) + calculateY(points[i + 1])) / 2;
                ctx.quadraticCurveTo(i * stepX, calculateY(points[i]), xMid, yMid);
            }
            ctx.lineTo(canvasWidth, calculateY(points[points.length - 1]));
            ctx.lineWidth = 3;
            ctx.strokeStyle = `rgb(${color})`;
            ctx.lineCap = "round";
            ctx.lineJoin = "round";
            ctx.stroke();
        }
    }, [isMedium, canvasWidth, seriesKey, up]);

    const sizeClasses = {
        small: "w-[155px] h-[155px]",
        medium: "w-[329px] h-[155px]",
        large: "w-[329px] h-[345px]",
    };

    return (
        <GlassPane className={clsx(
            "relative overflow-hidden group py-4 flex flex-col justify-between transition-all duration-300",
            sizeClasses[size]
        )}>
            <StaleBadge show={stale} />
            {/* Header */}
            <div className="px-5 flex justify-between items-start z-10">
                <div className="flex items-center gap-3">
                    <div className="w-8 h-8 rounded-full bg-black flex items-center justify-center shadow-lg">
                        <span className="text-white font-bold text-xs">{quote?.symbol.charAt(0) ?? ''}</span>
                    </div>
                    <div>
                        <div className="flex items-baseline gap-1">
                            <span className="font-bold text-lg leading-none">{quote?.symbol ?? '—'}</span>
                        </div>
                    </div>
                </div>

                <div className="flex flex-col items-end">
                    <span className="font-bold text-xl">{quote ? `$${quote.price.toFixed(2)}` : '—'}</span>
                    {quote && (
                        <span className={clsx("flex items-center text-xs font-bold gap-0.5", up ? "text-green-500" : "text-red-500")}>
                            {up ? <ArrowUpRight size={12} /> : <ArrowDownRight size={12} />}
                            <span>{`${up ? '+' : ''}${quote.change_pct.toFixed(2)}%`}</span>
                        </span>
                    )}
                </div>
            </div>

            {/* Medium Layout Extras */}
            {size === 'medium' && (
                <div className="px-5 mt-1 flex gap-4 opacity-70">
                    <div className="flex items-center gap-1.5">
                        <TrendingUp size={12} className="text-green-500" />
                        <span className="text-xs font-semibold">Bullish</span>
                    </div>
                    <div className="flex items-center gap-1.5">
                        <DollarSign size={12} className="text-white/60" />
                        <span className="text-xs font-medium text-white/60">Vol: 45.2M</span>
                    </div>
                </div>
            )}

            {/* Chart Area */}
            <div className="absolute bottom-0 left-0 right-0 h-[100px] z-0">
                <canvas ref={canvasRef} className="w-full h-full object-cover opacity-80 group-hover:opacity-100 transition-opacity" />
            </div>

            {/* Overlay Gradient for seamless chart fade */}
            <div className="absolute bottom-0 left-0 right-0 h-16 bg-gradient-to-t from-[var(--glass-surface)] to-transparent pointer-events-none opacity-20" />
        </GlassPane>
    );
};
