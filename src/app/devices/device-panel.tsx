"use client";

import { PhoneCard } from "@/components/connection/phone-card";
import { PhoneIcon } from "@/components/icons";
import { ButtonLink } from "@/components/ui/button";
import { EmptyState } from "@/components/ui/empty-state";
import { useMessages } from "@/hooks/use-language";
import { useStatus } from "@/hooks/use-status";
import type { PhonePlatform } from "@/types/device";

const phonePlatforms: readonly PhonePlatform[] = ["ios", "android"];

export function DevicePanel() {
  const { connection } = useStatus();
  const { devices, phones } = useMessages();

  if (connection.state === "connected" || connection.state === "connecting") {
    return (
      <PhoneCard
        phone={connection.phone}
        stats={connection.state === "connected" ? connection.stats : null}
      />
    );
  }

  return (
    <EmptyState
      art={phonePlatforms.map((platform) => ({
        icon: PhoneIcon,
        caption: phones[platform],
      }))}
      title={devices.empty}
      description={devices.emptyDetail}
    >
      <ButtonLink href="/">{devices.go}</ButtonLink>
    </EmptyState>
  );
}
