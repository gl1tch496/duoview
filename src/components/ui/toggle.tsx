import { cn } from "@/lib/cn";

interface ToggleProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  /** The switch's accessible name. */
  label: string;
  disabled?: boolean;
}

export function Toggle({ checked, onChange, label, disabled }: ToggleProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={cn(
        "inline-flex h-7 w-12 shrink-0 items-center rounded-full border p-0.5 transition enabled:active:scale-[0.98] disabled:cursor-not-allowed disabled:opacity-50",
        checked
          ? "mesh border-transparent"
          : "border-line-strong bg-raised enabled:hover:border-muted",
      )}
    >
      <span
        aria-hidden="true"
        className={cn(
          "size-5 rounded-full transition",
          checked ? "translate-x-5 bg-on-mesh rtl:-translate-x-5" : "bg-muted",
        )}
      />
    </button>
  );
}
