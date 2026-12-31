import Link from "next/link";
import type { ComponentProps, ReactNode } from "react";

import { cn } from "@/lib/cn";

type Variant = "primary" | "secondary";

const base =
  "inline-flex h-11 shrink-0 items-center justify-center gap-2 rounded-control px-5 text-sm font-semibold whitespace-nowrap transition enabled:hover:-translate-y-px enabled:active:translate-y-0 enabled:active:scale-[0.98] disabled:cursor-not-allowed disabled:opacity-50";

// Links are never :enabled, so they need their own hover and press states.
const linkMotion =
  "hover:-translate-y-px active:translate-y-0 active:scale-[0.98]";

const variants: Record<Variant, string> = {
  primary: "mesh mesh-melt",
  secondary:
    "border border-line bg-raised text-text hover:border-line-strong",
};

interface ButtonProps extends ComponentProps<"button"> {
  variant?: Variant;
}

export function Button({
  variant = "primary",
  type = "button",
  className,
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      className={cn(base, variants[variant], className)}
      {...props}
    />
  );
}

interface ButtonLinkProps {
  href: string;
  variant?: Variant;
  className?: string;
  children: ReactNode;
}

export function ButtonLink({
  variant = "primary",
  className,
  ...props
}: ButtonLinkProps) {
  return (
    <Link
      className={cn(base, linkMotion, variants[variant], className)}
      {...props}
    />
  );
}
