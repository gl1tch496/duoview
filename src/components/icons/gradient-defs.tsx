export const BRAND_GRADIENT_ID = "duoview-brand-gradient";

/**
 * The gradient behind every brand icon. Render it once, in the root layout.
 *
 * It uses the 24x24 icon grid instead of each path's own box, because a straight
 * line has a box with no height and would not be painted. The SVG has no size
 * rather than `display: none`, which would disable the gradient.
 */
export function GradientDefs() {
  return (
    <svg
      width="0"
      height="0"
      aria-hidden="true"
      focusable="false"
      className="pointer-events-none absolute"
    >
      <defs>
        <linearGradient
          id={BRAND_GRADIENT_ID}
          gradientUnits="userSpaceOnUse"
          x1="3"
          y1="2"
          x2="21"
          y2="22"
        >
          <stop offset="0" style={{ stopColor: "var(--color-blue)" }} />
          <stop offset="0.35" style={{ stopColor: "var(--color-lavender)" }} />
          <stop offset="0.7" style={{ stopColor: "var(--color-pink)" }} />
          <stop offset="1" style={{ stopColor: "var(--color-coral)" }} />
        </linearGradient>
      </defs>
    </svg>
  );
}
