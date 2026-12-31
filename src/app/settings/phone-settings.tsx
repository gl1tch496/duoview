"use client";

import { Card } from "@/components/ui/card";
import { Notice } from "@/components/ui/notice";
import { useMessages } from "@/hooks/use-language";
import { useSettings } from "@/hooks/use-settings";
import { cn } from "@/lib/cn";
import type { Quality } from "@/types/app";

const qualities: readonly Quality[] = ["smooth", "balanced", "sharp"];

export function PhoneSettings() {
  const { settings, error, change } = useSettings();
  const { settings: text, problem } = useMessages();

  return (
    <>
      {error && <Notice>{problem(error)}</Notice>}
      <Card className="px-6">
        <fieldset disabled={!settings} className="py-5">
          <legend className="float-start mb-3 w-full font-semibold">
            {text.quality}
          </legend>
          <div className="clear-both grid grid-cols-3 gap-3">
            {qualities.map((value) => {
              const chosen = settings?.quality === value;
              return (
                <label
                  key={value}
                  className={cn(
                    "cursor-pointer rounded-control border p-4 transition has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-focus",
                    chosen
                      ? "mesh border-transparent"
                      : "border-line bg-raised hover:border-line-strong",
                  )}
                >
                  <input
                    type="radio"
                    name="quality"
                    className="sr-only"
                    checked={chosen}
                    onChange={() => change({ quality: value })}
                  />
                  <span className="block text-sm font-semibold">{text[value]}</span>
                  <span
                    className={cn(
                      "mt-1 block text-xs text-pretty",
                      !chosen && "text-muted",
                    )}
                  >
                    {text[`${value}Detail`]}
                  </span>
                </label>
              );
            })}
          </div>
        </fieldset>
      </Card>
    </>
  );
}
