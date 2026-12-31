import type { DesktopOs } from "@/types/app";

export const site = {
  name: "Duoview",
  description:
    "Turn an iPhone or Android phone into a second screen for your computer.",
} as const;

/** How the collapsed sidebar is remembered between launches. */
export const sidebarStorage = {
  key: "duoview:sidebar",
  collapsed: "collapsed",
} as const;

/** Lets the window open in the right language before Rust has answered. */
export const languageStorage = { key: "duoview:language" } as const;

export const desktopOsLabels: Record<DesktopOs, string> = {
  windows: "Windows",
  macos: "macOS",
  linux: "Linux",
};
