"use client";

import { useEffect, useState } from "react";

import { problemOf, listDisplays } from "@/lib/tauri";
import type { Display, Problem } from "@/types/app";

const CHECK_EVERY_MS = 3000;

/** Reads the screens, and notices when one is added or removed. */
export function useDisplays() {
  const [displays, setDisplays] = useState<Display[] | null>(null);
  const [error, setError] = useState<Problem | null>(null);

  useEffect(() => {
    let current = true;
    const read = () =>
      listDisplays()
        .then((next) => {
          if (!current) return;
          setDisplays(next);
          setError(null);
        })
        .catch((reason) => {
          if (current) setError(problemOf(reason));
        });
    void read();
    const timer = setInterval(read, CHECK_EVERY_MS);
    return () => {
      current = false;
      clearInterval(timer);
    };
  }, []);

  return { displays, error };
}
