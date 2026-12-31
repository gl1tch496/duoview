"use client";

import { useSyncExternalStore } from "react";

import { sidebarStorage } from "@/config/site";

const listeners = new Set<() => void>();

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** The attribute on <html> is the source of truth, and globals.css reads it. */
function isCollapsed() {
  return document.documentElement.dataset.sidebar === sidebarStorage.collapsed;
}

export function toggleSidebar() {
  const next = isCollapsed() ? "expanded" : sidebarStorage.collapsed;
  document.documentElement.dataset.sidebar = next;
  try {
    localStorage.setItem(sidebarStorage.key, next);
  } catch {
    // Storage can be unavailable. The sidebar still works for this session.
  }
  listeners.forEach((listener) => listener());
}

export function useSidebar() {
  const collapsed = useSyncExternalStore(subscribe, isCollapsed, () => false);
  return { collapsed, toggle: toggleSidebar };
}
