"use client";

import { useState } from "react";

import { problemOf, updateSettings } from "@/lib/tauri";
import type { Problem, Settings } from "@/types/app";
import { useStatus } from "./use-status";

/** Reads and changes the settings. Rust reports each change back. */
export function useSettings() {
  const { settings } = useStatus();
  const [error, setError] = useState<Problem | null>(null);

  const change = async (changes: Partial<Settings>) => {
    if (!settings) return;
    try {
      await updateSettings({ ...settings, ...changes });
      setError(null);
    } catch (reason) {
      setError(problemOf(reason));
    }
  };

  return { settings, error, change };
}
