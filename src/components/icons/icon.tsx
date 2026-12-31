import { Mobile, type Icon as IconsaxIcon } from "iconsax-reactjs";

import { cn } from "@/lib/cn";
import { BRAND_GRADIENT_ID } from "./gradient-defs";

export type IconComponent = IconsaxIcon;
export type IconTone = "muted" | "default" | "brand";

/**
 * iconsax-reactjs 0.0.8 draws the Linear phone 3 units left and 1 unit above the
 * center of its 24x24 grid. This moves it back.
 */
const phoneCorrection = { transform: "translate(12.5%, 4.1667%)" };

interface IconProps {
  icon: IconComponent;
  size?: number;
  /** "brand" uses the Bold variant with the brand gradient, the others Linear. */
  tone?: IconTone;
  /** Describes the icon to screen readers. Leave it out next to visible text. */
  label?: string;
  className?: string;
}

export function Icon({
  icon: Glyph,
  size = 24,
  tone = "default",
  label,
  className,
}: IconProps) {
  const brand = tone === "brand";
  return (
    <Glyph
      size={size}
      variant={brand ? "Bold" : "Linear"}
      color={brand ? `url(#${BRAND_GRADIENT_ID})` : "currentColor"}
      className={cn("shrink-0", tone === "muted" && "text-muted", className)}
      style={Glyph === Mobile && !brand ? phoneCorrection : undefined}
      focusable="false"
      {...(label
        ? { role: "img", "aria-label": label }
        : { "aria-hidden": true })}
    />
  );
}
