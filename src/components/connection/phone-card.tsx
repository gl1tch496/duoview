"use client";

import { Icon, PhoneIcon } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Details } from "@/components/ui/details";
import { useMessages } from "@/hooks/use-language";
import { disconnect } from "@/lib/tauri";
import type { Phone, Stats } from "@/types/device";

interface PhoneCardProps {
  phone: Phone;
  /** Null while the picture is starting. */
  stats: Stats | null;
}

export function PhoneCard({ phone, stats }: PhoneCardProps) {
  const { phone: text, phones } = useMessages();

  return (
    <Card>
      <div className="flex items-center gap-4 border-b border-line px-6 py-5">
        <Icon icon={PhoneIcon} size={32} tone="brand" />
        <div className="me-auto">
          <h2 className="font-semibold">{phones[phone.platform]}</h2>
          <p className="text-sm text-muted">
            {stats ? text.connected : text.starting}
          </p>
        </div>
        <Button variant="secondary" onClick={() => disconnect()}>
          {text.disconnect}
        </Button>
      </div>
      <Details
        rows={[
          { label: text.address, value: <bdi dir="ltr">{phone.address}</bdi> },
          {
            label: text.size,
            value: stats && (
              <bdi dir="ltr">
                {stats.width} × {stats.height}
              </bdi>
            ),
          },
          { label: text.frames, value: stats?.framesPerSecond },
          {
            label: text.data,
            value: stats && (
              <bdi dir="ltr">
                {(stats.kilobitsPerSecond / 1000).toFixed(1)} Mbps
              </bdi>
            ),
          },
          {
            label: text.delay,
            value:
              stats &&
              (stats.roundTripMs === null ? (
                text.measuring
              ) : (
                <bdi dir="ltr">{stats.roundTripMs} ms</bdi>
              )),
          },
          {
            label: text.encoder,
            value: stats && (stats.hardwareEncoder ? text.graphicsCard : text.processor),
          },
        ]}
      />
      <p className="border-t border-line px-6 py-4 text-sm text-muted">
        {text.note}
      </p>
    </Card>
  );
}
