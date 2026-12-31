import { spring } from "motion";
import type { CSSProperties } from "react";
import type { Transition } from "motion/react";

/** Durations in seconds. */
const duration = {
  hover: 0.18,
  page: 0.15,
  melt: 0.6,
  morph: 24,
  appear: 1.8,
  flow: 0.9,
  open: 0.7,
} as const;

const ease = {
  out: [0.22, 1, 0.36, 1],
  inOut: [0.45, 0, 0.55, 1],
} as const;

/** The no-bounce spring shared by the sidebar and its active pill. */
const sidebarSpring = { visualDuration: 0.3, bounce: 0 } as const;

export const transitions = {
  pill: { type: "spring", ...sidebarSpring },
  page: { duration: duration.page, ease: ease.out },
  tooltip: { duration: duration.page, ease: ease.out },
} satisfies Record<string, Transition>;

/** The time between two steps of the moving background, in milliseconds. */
export const streaksStep = 50;

/** How far things move, in pixels. */
export const distance = { page: 4, tooltip: 4 } as const;

const cubicBezier = (points: readonly number[]) =>
  `cubic-bezier(${points.join(", ")})`;

/**
 * The same values for CSS transitions. The root layout sets them on <html>, and
 * globals.css uses them.
 */
export const motionCssVariables = {
  "--motion-hover": `${duration.hover * 1000}ms`,
  "--motion-melt": `${duration.melt * 1000}ms`,
  "--motion-morph": `${duration.morph}s`,
  "--motion-appear": `${duration.appear}s`,
  "--motion-flow": `${duration.flow}s`,
  "--motion-open": `${duration.open}s`,
  "--motion-ease-out": cubicBezier(ease.out),
  "--motion-ease-in-out": cubicBezier(ease.inOut),
  // A duration followed by a linear() easing that traces the spring.
  "--motion-sidebar": String(
    spring(sidebarSpring.visualDuration, sidebarSpring.bounce),
  ),
} as CSSProperties;
