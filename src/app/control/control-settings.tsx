"use client";

import {
  Icon,
  KeyboardIcon,
  LockIcon,
  MediaIcon,
  MouseIcon,
  type IconComponent,
} from "@/components/icons";
import { ButtonLink } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Notice } from "@/components/ui/notice";
import { Toggle } from "@/components/ui/toggle";
import { useMessages } from "@/hooks/use-language";
import { useSettings } from "@/hooks/use-settings";
import { useStatus } from "@/hooks/use-status";
import type { Settings } from "@/types/app";

type Permission =
  | "touchControl"
  | "keyboardControl"
  | "mediaControl"
  | "lockControl";

const permissions: {
  name: Permission;
  icon: IconComponent;
  /** Its texts, the second one with "Detail" after it. */
  text: "touch" | "keyboard" | "media" | "lock";
}[] = [
  {
    name: "touchControl",
    icon: MouseIcon,
    text: "touch",
  },
  {
    name: "keyboardControl",
    icon: KeyboardIcon,
    text: "keyboard",
  },
  {
    name: "mediaControl",
    icon: MediaIcon,
    text: "media",
  },
  {
    name: "lockControl",
    icon: LockIcon,
    text: "lock",
  },
];

export function ControlSettings() {
  const { settings, error, change } = useSettings();
  const { connection } = useStatus();
  const connected = connection.state === "connected";
  const { connect, control, problem } = useMessages();

  return (
    <>
      {error && <Notice>{problem(error)}</Notice>}
      <Card className="divide-y divide-line px-6">
        {permissions.map(({ name, icon, text }) => {
          const allowed = settings?.[name] ?? false;
          return (
            <div key={name} className="flex items-center gap-5 py-5">
              <Icon icon={icon} size={28} tone={allowed ? "brand" : "muted"} />
              <div className="me-auto min-w-0">
                <h2 className="font-semibold">{control[text]}</h2>
                <p className="text-sm text-pretty text-muted">{control[`${text}Detail`]}</p>
              </div>
              <Toggle
                label={control[text]}
                checked={allowed}
                disabled={!settings}
                onChange={(on) => change({ [name]: on } as Partial<Settings>)}
              />
            </div>
          );
        })}
      </Card>
      <Card className="flex items-center gap-6 px-6 py-5">
        <p className="me-auto text-sm text-pretty text-muted">
          {connected ? control.connected : control.disconnected}
        </p>
        {!connected && <ButtonLink href="/">{connect.start}</ButtonLink>}
      </Card>
    </>
  );
}
