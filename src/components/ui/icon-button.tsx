import type { ComponentProps } from "react";

import { Icon, type IconComponent } from "@/components/icons";
import { cn } from "@/lib/cn";

interface IconButtonProps extends Omit<ComponentProps<"button">, "children"> {
  icon: IconComponent;
  /** The button's accessible name. */
  label: string;
}

export function IconButton({
  icon,
  label,
  type = "button",
  className,
  ...props
}: IconButtonProps) {
  return (
    <button
      type={type}
      aria-label={label}
      className={cn(
        "inline-flex size-12 items-center justify-center rounded-control text-muted transition enabled:hover:bg-raised enabled:hover:text-text enabled:active:scale-[0.98] disabled:cursor-not-allowed disabled:opacity-50",
        className,
      )}
      {...props}
    >
      <Icon icon={icon} />
    </button>
  );
}
