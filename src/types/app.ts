/** Keep in sync with `DesktopOs` in `src-tauri/src/commands/app.rs`. */
export type DesktopOs = "windows" | "macos" | "linux";

/** Keep in sync with `AppInfo` in `src-tauri/src/commands/app.rs`. */
export interface AppInfo {
  name: string;
  version: string;
  os: DesktopOs;
}

/** Keep in sync with `Display` in `src-tauri/src/display/mod.rs`. */
export interface Display {
  id: string;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  primary: boolean;
}

/** Keep in sync with `Quality` in `src-tauri/src/settings.rs`. */
export type Quality = "smooth" | "balanced" | "sharp";

/** Keep in sync with `Language` in `src-tauri/src/settings.rs`. */
export type Language = "en" | "ar";

/** Keep in sync with `Problem` in `src-tauri/src/error.rs`. */
export interface Problem {
  code: string;
  /** The whole message in English. */
  message: string;
  doing: string | null;
  why: string | null;
}

/** Keep in sync with `Settings` in `src-tauri/src/settings.rs`. */
export interface Settings {
  touchControl: boolean;
  keyboardControl: boolean;
  mediaControl: boolean;
  lockControl: boolean;
  quality: Quality;
  language: Language;
  /** The screen to show, or null for the main one. */
  displayId: string | null;
}
