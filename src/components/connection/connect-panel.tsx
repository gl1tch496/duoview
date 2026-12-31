"use client";

import { useState } from "react";

import { DisplayIcon, PhoneIcon } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { EmptyState } from "@/components/ui/empty-state";
import { Notice } from "@/components/ui/notice";
import { useMessages } from "@/hooks/use-language";
import { useStatus } from "@/hooks/use-status";
import { disconnect, problemOf, startPairing } from "@/lib/tauri";
import type { Problem } from "@/types/app";
import { PhoneCard } from "./phone-card";
import { QrImage } from "./qr-image";

export function ConnectPanel() {
  const { connection, problem } = useStatus();
  const [error, setError] = useState<Problem | null>(null);

  const messages = useMessages();
  const text = messages.connect;

  const start = () => {
    setError(null);
    startPairing().catch((reason) => setError(problemOf(reason)));
  };

  if (connection.state === "connected" || connection.state === "connecting") {
    return (
      <PhoneCard
        phone={connection.phone}
        stats={connection.state === "connected" ? connection.stats : null}
      />
    );
  }

  if (connection.state === "pairing") {
    return (
      <Card className="flex items-center gap-8 p-8">
        <QrImage qr={connection.qr} label={text.code} />
        <div className="min-w-0 space-y-6">
          <h2 className="text-2xl font-semibold tracking-tight">
            {text.scan}
          </h2>
          <ol className="space-y-4 text-sm leading-relaxed text-pretty text-muted">
            {text.steps.map((step, index) => (
              <li key={step} className="flex gap-3">
                <span
                  aria-hidden="true"
                  className="mesh flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-bold"
                >
                  {index + 1}
                </span>
                {step}
              </li>
            ))}
          </ol>
          <p className="text-sm text-pretty text-muted">
            {text.firewall}
          </p>
          <Button variant="secondary" onClick={() => disconnect()}>
            {text.cancel}
          </Button>
        </div>
      </Card>
    );
  }

  const failed = error ?? problem;
  return (
    <div className="space-y-4">
      {failed && <Notice>{messages.problem(failed)}</Notice>}
      <EmptyState
        art={[{ icon: DisplayIcon }, { icon: PhoneIcon }]}
        title={text.heading}
        description={text.text}
      >
        <Button onClick={start} disabled={connection.state === "approval"}>
          {text.start}
        </Button>
      </EmptyState>
    </div>
  );
}
