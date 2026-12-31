import Link from "next/link";

import { Icon } from "@/components/icons";
import { Tooltip } from "@/components/ui/tooltip";
import type { NavigationItem } from "@/config/navigation";
import { cn } from "@/lib/cn";

interface SidebarItemProps {
  item: NavigationItem;
  label: string;
  active: boolean;
  collapsed: boolean;
}

export function SidebarItem({
  item,
  label,
  active,
  collapsed,
}: SidebarItemProps) {
  return (
    <li>
      <Tooltip text={label} disabled={!collapsed}>
        <Link
          href={item.href}
          aria-current={active ? "page" : undefined}
          className={cn(
            "group relative flex h-12 items-center rounded-control transition active:scale-[0.98]",
            active ? "text-text" : "text-muted hover:bg-raised hover:text-text",
          )}
        >
          {/* As wide as the collapsed row, so the icon never moves. */}
          <span className="relative flex size-12 shrink-0 items-center justify-center">
            <Icon
              icon={item.icon}
              className={cn("transition", active && "opacity-0")}
            />
            <Icon
              icon={item.icon}
              tone="brand"
              className={cn("absolute transition", !active && "opacity-0")}
            />
          </span>
          <span className="sidebar-label pe-4 text-sm font-medium">
            {label}
          </span>
        </Link>
      </Tooltip>
    </li>
  );
}
