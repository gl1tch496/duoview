"use client";

import { motion } from "motion/react";
import Image from "next/image";
import { usePathname } from "next/navigation";
import { useEffect } from "react";

import { SidebarIcon } from "@/components/icons";
import { IconButton } from "@/components/ui/icon-button";
import { Tooltip } from "@/components/ui/tooltip";
import { navigation } from "@/config/navigation";
import { site } from "@/config/site";
import { useMessages } from "@/hooks/use-language";
import { useSidebar } from "@/hooks/use-sidebar";
import { transitions } from "@/lib/motion";
import { SidebarItem } from "./sidebar-item";
import { Streaks } from "@/components/ui/streaks";

export function Sidebar() {
  const pathname = usePathname();
  const { collapsed, toggle } = useSidebar();
  const { navigation: text } = useMessages();
  const activeIndex = navigation.findIndex((item) => item.href === pathname);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const modifier = event.ctrlKey || event.metaKey;
      if (!modifier || event.altKey || event.shiftKey || event.repeat) return;
      if (event.key.toLowerCase() !== "b") return;
      event.preventDefault();
      toggle();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [toggle]);

  return (
    <aside className="sidebar-frame absolute flex flex-col inset-y-0 start-0 z-10 border-e border-line bg-surface">
      {/* As wide as the open sidebar, so the picture stays still when it closes. */}
      <Streaks className="streaks-frame sidebar-streaks absolute inset-y-0 start-0 -z-10" />
      <div className="flex items-center px-3 pt-4 pb-6">
        {/* As wide as the collapsed row, so the logo never moves. */}
        <span className="flex size-12 shrink-0 items-center justify-center">
          <Image src="/logo.png" alt="" width={40} height={40} priority />
        </span>
        <span className="sidebar-label ps-1 text-lg font-semibold tracking-tight">
          {site.name}
        </span>
      </div>
      <nav aria-label={text.label} className="px-3">
        <ul className="relative isolate">
          {activeIndex >= 0 && (
            <motion.li
              aria-hidden="true"
              role="presentation"
              className="absolute inset-x-0 top-0 -z-10 h-12 rounded-control border border-line-strong bg-raised"
              initial={false}
              animate={{ y: `${activeIndex * 100}%` }}
              transition={transitions.pill}
            />
          )}
          {navigation.map((item, index) => (
            <SidebarItem
              key={item.href}
              item={item}
              label={text[item.name]}
              active={index === activeIndex}
              collapsed={collapsed}
            />
          ))}
        </ul>
      </nav>
      <div className="mt-auto flex p-3">
        <Tooltip text={text.expand} disabled={!collapsed}>
          <IconButton
            icon={SidebarIcon}
            label={collapsed ? text.expand : text.collapse}
            className="rtl:-scale-x-100"
            aria-expanded={!collapsed}
            aria-keyshortcuts="Control+B Meta+B"
            onClick={toggle}
          />
        </Tooltip>
      </div>
    </aside>
  );
}
