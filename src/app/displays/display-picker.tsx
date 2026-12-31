"use client";

import { Icon, SelectedIcon } from "@/components/icons";
import { Card } from "@/components/ui/card";
import { Notice } from "@/components/ui/notice";
import { useDisplays } from "@/hooks/use-displays";
import { useMessages } from "@/hooks/use-language";
import { useSettings } from "@/hooks/use-settings";
import { useStatus } from "@/hooks/use-status";
import { cn } from "@/lib/cn";

export function DisplayPicker() {
  const { displays, error } = useDisplays();
  const { settings, error: settingsError, change } = useSettings();
  const { connection } = useStatus();
  const connected = connection.state === "connected";
  const failed = error ?? settingsError;
  const { displays: text, problem } = useMessages();

  const isChosen = (display: { id: string; primary: boolean }) =>
    settings !== null &&
    (settings.displayId === null
      ? display.primary
      : settings.displayId === display.id);
  const missing =
    displays !== null && settings !== null && !displays.some(isChosen);

  return (
    <div className="space-y-4">
      {failed && <Notice>{problem(failed)}</Notice>}
      {missing && <Notice>{text.missing}</Notice>}
      <fieldset disabled={!settings} className="space-y-3">
        <legend className="sr-only">{text.legend}</legend>
        {displays?.map((display) => {
          const chosen = isChosen(display);
          return (
            <label
              key={display.id}
              className={cn(
                "flex cursor-pointer items-center gap-5 rounded-card border bg-surface p-5 transition has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-focus",
                chosen
                  ? "border-line-strong"
                  : "border-line hover:border-line-strong",
              )}
            >
              <input
                type="radio"
                name="display"
                className="sr-only"
                checked={chosen}
                onChange={() => change({ displayId: display.id })}
              />
              <span className="flex h-16 w-24 shrink-0 items-center justify-center">
                <span
                  aria-hidden="true"
                  className={cn(
                    "max-h-full max-w-full rounded-md border",
                    display.width >= display.height ? "w-full" : "h-full",
                    chosen
                      ? "mesh border-transparent"
                      : "border-line-strong bg-raised",
                  )}
                  style={{ aspectRatio: display.width / display.height }}
                />
              </span>
              <span className="me-auto min-w-0">
                <span className="block truncate font-semibold">
                  <bdi>{display.name}</bdi>
                </span>
                <span className="block text-sm text-muted tabular-nums">
                  <bdi dir="ltr">
                    {display.width} × {display.height}
                  </bdi>
                  {display.primary && ` · ${text.main}`}
                </span>
              </span>
              {chosen && (
                <span className="flex shrink-0 items-center gap-2 text-sm font-medium">
                  <Icon icon={SelectedIcon} tone="brand" />
                  {connected ? text.shown : text.willShow}
                </span>
              )}
            </label>
          );
        })}
      </fieldset>
      <Card className="px-6 py-5">
        <h2 className="font-semibold">{text.extra}</h2>
        <p className="mt-1 text-sm leading-relaxed text-pretty text-muted">
          {text.extraDetail}
        </p>
      </Card>
    </div>
  );
}
