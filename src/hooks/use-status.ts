"use client";

import { useSyncExternalStore } from "react";

import { watchStatus } from "@/lib/tauri";
import type { Settings } from "@/types/app";
import type { Update } from "@/types/device";

/** The settings are null until Rust has answered. */
type Status = Omit<Update, "settings"> & { settings: Settings | null };

const initial: Status = {
  connection: { state: "idle" },
  problem: null,
  settings: null,
};

let status = initial;
let watching = false;
const listeners = new Set<() => void>();

function subscribe(listener: () => void) {
  listeners.add(listener);
  if (!watching) {
    watching = true;
    void watchStatus((update) => {
      status = update;
      listeners.forEach((notify) => notify());
    });
  }
  return () => {
    listeners.delete(listener);
  };
}

/** Follows the phone connection. All components share one subscription. */
export function useStatus(): Status {
  return useSyncExternalStore(
    subscribe,
    () => status,
    () => initial,
  );
}
