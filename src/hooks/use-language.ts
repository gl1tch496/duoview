"use client";

import { useEffect, useSyncExternalStore } from "react";

import { languageStorage } from "@/config/site";
import { directionOf, messages } from "@/i18n";
import type { Language } from "@/types/app";

const listeners = new Set<() => void>();

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** The attribute on <html> is set before the first paint, see layout.tsx. */
const read = (): Language =>
  document.documentElement.lang === "ar" ? "ar" : "en";

/** Turns the whole window around. The setting itself is saved by Rust. */
function show(language: Language) {
  const page = document.documentElement;
  if (page.lang === language) return;
  page.lang = language;
  page.dir = directionOf(language);
  try {
    localStorage.setItem(languageStorage.key, language);
  } catch {
    // Without storage the window opens in English and then changes.
  }
  listeners.forEach((listener) => listener());
}

export function useLanguage(): Language {
  return useSyncExternalStore(subscribe, read, () => "en");
}

/** The texts in the language of the app. */
export function useMessages() {
  return messages[useLanguage()];
}

/** Follows the saved language. Used once, by the app shell. */
export function useSavedLanguage(saved: Language | undefined) {
  const language = useLanguage();

  useEffect(() => {
    if (saved) show(saved);
  }, [saved]);

  // The exported pages are English, so globals.css hides them until React has
  // put in the Arabic texts.
  useEffect(() => {
    if (read() === language) document.documentElement.dataset.ready = "";
  }, [language]);
}
