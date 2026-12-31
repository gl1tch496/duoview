"use client";

import { useEffect, useState } from "react";

import { Card } from "@/components/ui/card";
import { Details } from "@/components/ui/details";
import { desktopOsLabels } from "@/config/site";
import { useMessages } from "@/hooks/use-language";
import { problemOf, getAppInfo } from "@/lib/tauri";
import type { AppInfo, Problem } from "@/types/app";

export function AppInfoCard() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [error, setError] = useState<Problem | null>(null);

  const { settings: text, problem } = useMessages();

  useEffect(() => {
    let current = true;
    getAppInfo()
      .then((next) => {
        if (current) setInfo(next);
      })
      .catch((reason) => {
        if (current) setError(problemOf(reason));
      });
    return () => {
      current = false;
    };
  }, []);

  return (
    <Card aria-labelledby="about-title">
      <h2
        id="about-title"
        className="border-b border-line px-6 py-5 font-semibold"
      >
        {text.about}
      </h2>
      {error ? (
        <p role="status" className="px-6 py-5 text-muted">
          {problem(error)}
        </p>
      ) : (
        <Details
          rows={[
            { label: text.app, value: info?.name },
            { label: text.version, value: info?.version },
            { label: text.system, value: info && desktopOsLabels[info.os] },
          ]}
        />
      )}
    </Card>
  );
}
