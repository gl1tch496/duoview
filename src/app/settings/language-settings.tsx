"use client";

import { Card } from "@/components/ui/card";
import { Notice } from "@/components/ui/notice";
import { useLanguage, useMessages } from "@/hooks/use-language";
import { useSettings } from "@/hooks/use-settings";
import { languageNames, languages } from "@/i18n";
import { cn } from "@/lib/cn";

export function LanguageSettings() {
  const { settings, error, change } = useSettings();
  const { settings: text, problem } = useMessages();
  const language = useLanguage();

  return (
    <>
      {error && <Notice>{problem(error)}</Notice>}
      <Card className="flex items-center gap-6 px-6 py-5">
        <div className="me-auto">
          <h2 id="language-title" className="font-semibold">
            {text.language}
          </h2>
          <p className="text-sm text-pretty text-muted">
            {text.languageDetail}
          </p>
        </div>
        <fieldset
          disabled={!settings}
          aria-labelledby="language-title"
          className="flex shrink-0 gap-1 rounded-control border border-line bg-raised p-1"
        >
          {languages.map((value) => (
            <label
              key={value}
              lang={value}
              className={cn(
                "cursor-pointer rounded-[0.625rem] px-4 py-2 text-sm font-semibold transition has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-focus",
                value === language ? "mesh" : "text-muted hover:text-text",
              )}
            >
              <input
                type="radio"
                name="language"
                className="sr-only"
                checked={value === language}
                onChange={() => change({ language: value })}
              />
              {languageNames[value]}
            </label>
          ))}
        </fieldset>
      </Card>
    </>
  );
}
