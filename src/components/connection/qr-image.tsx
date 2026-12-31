import { Streaks } from "@/components/ui/streaks";
import type { QrCode } from "@/types/device";

/** Scanners need empty space around the code, four squares wide. */
const MARGIN = 4;
/** The corner markers are always this wide. */
const MARKER = 7;
/** The space for the logo. The code repairs what is missing there, see qr.rs. */
const LOGO = 9;
/** How wide a streak is, compared to a square. */
const STREAK = 0.8;

/**
 * Draws the code as upright streaks, like the background: squares that touch above
 * each other become one rounded line.
 */
function streaksOf({ size, squares }: QrCode) {
  const logoStart = (size - LOGO) / 2;
  const inLogo = (at: number) => at >= logoStart && at < logoStart + LOGO;
  const nearStart = (at: number) => at < MARKER;
  const nearEnd = (at: number) => at >= size - MARKER;
  const drawn = (x: number, y: number) =>
    y < size &&
    squares[y * size + x] === "1" &&
    !(inLogo(x) && inLogo(y)) &&
    !(nearStart(x) && (nearStart(y) || nearEnd(y))) &&
    !(nearEnd(x) && nearStart(y));

  const streaks: { x: number; y: number; length: number }[] = [];
  for (let x = 0; x < size; x += 1) {
    for (let y = 0; y < size; y += 1) {
      const start = y;
      while (drawn(x, y)) y += 1;
      if (y > start) streaks.push({ x, y: start, length: y - start });
    }
  }
  return streaks;
}

/** Some scanners cannot find markers that are rounder than this. */
function Marker({ x, y, color }: { x: number; y: number; color: string }) {
  return (
    <g style={{ color }}>
      <rect
        x={x + 0.5}
        y={y + 0.5}
        width={MARKER - 1}
        height={MARKER - 1}
        rx={0.1}
        fill="none"
        stroke="currentColor"
      />
      <rect x={x + 2} y={y + 2} width={3} height={3} rx={0.9} fill="currentColor" />
    </g>
  );
}

interface QrImageProps {
  qr: QrCode;
  /** What a screen reader says. */
  label: string;
}

export function QrImage({ qr, label }: QrImageProps) {
  const { size } = qr;
  const side = size + MARGIN * 2;
  const gap = (1 - STREAK) / 2;
  const logo = LOGO - 1;

  return (
    <div className="qr-appear relative isolate shrink-0 overflow-hidden rounded-panel p-3">
      <Streaks className="banner-streaks streaks-late absolute inset-0 -z-10" />
      <svg
        viewBox={`${-MARGIN} ${-MARGIN} ${side} ${side}`}
        role="img"
        aria-label={label}
        className="size-72 rounded-card bg-text"
      >
        <defs>
          <linearGradient
            id="qr-colors"
            gradientUnits="userSpaceOnUse"
            x1="0"
            y1="0"
            x2={size}
            y2={size * 0.35}
          >
            <stop offset="0" style={{ stopColor: "var(--color-ink-blue)" }} />
            <stop offset="0.35" style={{ stopColor: "var(--color-ink-violet)" }} />
            <stop offset="0.7" style={{ stopColor: "var(--color-ink-pink)" }} />
            <stop offset="1" style={{ stopColor: "var(--color-ink-coral)" }} />
          </linearGradient>
        </defs>
        <g fill="url(#qr-colors)">
          {streaksOf(qr).map(({ x, y, length }) => (
            <rect
              key={`${x} ${y}`}
              x={x + gap}
              y={y + gap / 2}
              width={STREAK}
              height={length - gap}
              rx={STREAK / 2}
            />
          ))}
        </g>
        <Marker x={0} y={0} color="var(--color-ink-blue)" />
        <Marker x={size - MARKER} y={0} color="var(--color-ink-coral)" />
        <Marker x={0} y={size - MARKER} color="var(--color-ink-violet)" />
        <image
          href="/logo.png"
          x={(size - logo) / 2}
          y={(size - logo) / 2}
          width={logo}
          height={logo}
        />
      </svg>
    </div>
  );
}
