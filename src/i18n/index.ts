import type { Language } from "@/types/app";
import { ar } from "./ar";
import { en, type Messages } from "./en";

export type { Messages };

export const messages: Record<Language, Messages> = { en, ar };

/** Each language in its own words, so it can always be found again. */
export const languageNames: Record<Language, string> = {
  en: "English",
  ar: "العربية",
};

export const languages = Object.keys(languageNames) as Language[];

export const directionOf = (language: Language) =>
  language === "ar" ? "rtl" : "ltr";
