"use client";

import { useEffect, useRef } from "react";

import { Icon, PhoneIcon } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { useLanguage, useMessages } from "@/hooks/use-language";
import { useStatus } from "@/hooks/use-status";
import type { Messages } from "@/i18n";
import { answerPhone } from "@/lib/tauri";
import type { Language, Settings } from "@/types/app";

/** What the phone may do, as the end of a sentence. */
function describeAbilities(
  settings: Settings,
  text: Messages["approval"],
  language: Language,
) {
  const abilities = [
    settings.touchControl && text.mouse,
    settings.keyboardControl && text.type,
    settings.mediaControl && text.media,
    settings.lockControl && text.lock,
  ].filter((ability) => ability !== false);
  return new Intl.ListFormat(language).format(abilities);
}

/** Asks about a phone that scanned the code. It shows on top of every page. */
export function ApprovalDialog() {
  const { connection, settings } = useStatus();
  const language = useLanguage();
  const { approval: text, phones } = useMessages();
  const abilities = settings
    ? describeAbilities(settings, text, language)
    : "";
  const phone = connection.state === "approval" ? connection.phone : null;
  const asking = phone !== null;
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    if (asking) dialog.current?.showModal();
    else dialog.current?.close();
  }, [asking]);

  return (
    <dialog
      ref={dialog}
      aria-labelledby="approval-title"
      onCancel={(event) => {
        event.preventDefault();
        void answerPhone(false);
      }}
      className="m-auto w-full max-w-md rounded-panel border border-line-strong bg-surface p-7 text-text backdrop:bg-canvas-bottom/70"
    >
      {phone && (
        <>
          <Icon icon={PhoneIcon} size={36} tone="brand" />
          <h2
            id="approval-title"
            className="mt-4 text-xl font-semibold tracking-tight"
          >
            {text.title(phones[phone.platform])}
          </h2>
          <p className="mt-2 leading-relaxed text-pretty text-muted">
            {text.sees(abilities)} {text.advice} {text.address}{" "}
            <bdi dir="ltr">{phone.address}</bdi>
          </p>
          <div className="mt-7 flex justify-end gap-3">
            <Button variant="secondary" onClick={() => answerPhone(false)}>
              {text.deny}
            </Button>
            <Button onClick={() => answerPhone(true)}>{text.allow}</Button>
          </div>
        </>
      )}
    </dialog>
  );
}
