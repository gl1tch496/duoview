import type { ReactNode } from "react";

import { Icon, type IconComponent } from "@/components/icons";
import { Streaks } from "./streaks";

interface ArtTile {
  icon: IconComponent;
  /** Shown under the icon, for example to tell two phones apart. */
  caption?: string;
}

interface EmptyStateProps {
  art: readonly ArtTile[];
  title: string;
  description: string;
  children?: ReactNode;
}

export function EmptyState({
  art,
  title,
  description,
  children,
}: EmptyStateProps) {
  return (
    <section className="overflow-hidden rounded-panel border border-line bg-surface p-2">
      <div className="relative isolate flex h-48 items-center justify-center gap-4 overflow-hidden rounded-card">
        <Streaks className="banner-streaks streaks-late absolute inset-0 -z-10" />
        {art.map(({ icon, caption }, index) => (
          <div
            key={caption ?? index}
            className="flex size-28 flex-col items-center justify-center gap-2 rounded-panel border border-line bg-surface text-text"
          >
            <Icon icon={icon} size={40} tone="brand" />
            {caption && <span className="text-sm font-medium">{caption}</span>}
          </div>
        ))}
      </div>
      <div className="flex flex-col items-start gap-6 px-6 pt-7 pb-6">
        <div className="space-y-2">
          <h2 className="text-2xl font-semibold tracking-tight text-balance">
            {title}
          </h2>
          <p className="max-w-[56ch] leading-relaxed text-pretty text-muted">
            {description}
          </p>
        </div>
        {children}
      </div>
    </section>
  );
}
