import type { ReactNode } from "react";

/** A short message about something that went wrong or ended. */
export function Notice({ children }: { children: ReactNode }) {
  return (
    <p
      role="status"
      className="rounded-card border border-line-strong bg-raised px-5 py-4 text-sm leading-relaxed text-pretty"
    >
      {children}
    </p>
  );
}
