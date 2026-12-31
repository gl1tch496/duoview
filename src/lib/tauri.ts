import { Channel, invoke, isTauri } from "@tauri-apps/api/core";

import type { AppInfo, Display, Problem, Settings } from "@/types/app";
import type { Update } from "@/types/device";

/** Calls Rust. In a normal browser there is no Rust side, so it fails. */
async function call<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  if (!isTauri()) {
    const problem: Problem = {
      code: "desktopOnly",
      message: "This only works in the Duoview desktop app.",
      doing: null,
      why: null,
    };
    throw problem;
  }
  return invoke<T>(command, args);
}

/** Rust sends a `Problem`. Tauri itself sends text, and JavaScript an Error. */
export function problemOf(error: unknown): Problem {
  if (typeof error === "object" && error !== null && "code" in error) {
    return error as Problem;
  }
  const message = error instanceof Error ? error.message : String(error);
  return { code: "other", message, doing: null, why: null };
}

export const getAppInfo = () => call<AppInfo>("get_app_info");

/** Calls back with the current status and then with every change. */
export function watchStatus(onUpdate: (update: Update) => void) {
  if (!isTauri()) return Promise.resolve();
  const channel = new Channel<Update>();
  channel.onmessage = onUpdate;
  return call<void>("watch_status", { channel });
}

export const startPairing = () => call<void>("start_pairing");
export const answerPhone = (allow: boolean) =>
  call<void>("answer_phone", { allow });
export const disconnect = () => call<void>("disconnect");

export const listDisplays = () => call<Display[]>("list_displays");

export const updateSettings = (settings: Settings) =>
  call<void>("update_settings", { settings });
