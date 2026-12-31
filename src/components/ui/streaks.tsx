import { cn } from "@/lib/cn";

/**
 * Streaks of light in the colors of the logo. Three pictures lie on top of each
 * other, and globals.css slowly turns one into the next.
 */
export function Streaks({ className }: { className?: string }) {
  return (
    <div
      aria-hidden="true"
      className={cn("pointer-events-none overflow-hidden", className)}
    >
      <div className="streaks bg-(image:--streaks-1)" />
      <div className="streaks streaks-second bg-(image:--streaks-2)" />
      <div className="streaks streaks-third bg-(image:--streaks-3)" />
    </div>
  );
}
