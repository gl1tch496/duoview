import type { ReactNode } from "react";

interface DetailsProps {
  rows: readonly { label: string; value: ReactNode }[];
}

/** Names and values in rows. Goes inside a Card. */
export function Details({ rows }: DetailsProps) {
  return (
    <dl className="divide-y divide-line px-6">
      {rows.map(({ label, value }) => (
        <div
          key={label}
          className="flex h-14 items-center justify-between gap-6"
        >
          <dt className="text-muted">{label}</dt>
          <dd className="truncate font-medium tabular-nums">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
