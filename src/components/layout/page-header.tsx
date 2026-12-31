"use client";

import type { NavigationItem } from "@/config/navigation";
import { useMessages } from "@/hooks/use-language";

export function PageHeader({ page }: { page: NavigationItem["name"] }) {
  const { title, description } = useMessages()[page];

  return (
    <header className="mb-8 space-y-1">
      <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
      <p className="text-muted">{description}</p>
    </header>
  );
}
