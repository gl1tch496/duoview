import type { Metadata } from "next";
import localFont from "next/font/local";

import { GradientDefs } from "@/components/icons";
import { AppShell } from "@/components/layout/app-shell";
import { languageStorage, sidebarStorage, site } from "@/config/site";
import { motionCssVariables } from "@/lib/motion";

import "./globals.css";

const figtree = localFont({
  src: "./fonts/figtree-latin-wght-normal.woff2",
  weight: "300 900",
  variable: "--font-figtree",
});

/** Only for Arabic letters. Latin ones and digits stay in Figtree. */
const readex = localFont({
  src: "./fonts/readex-pro-arabic-wght-normal.woff2",
  weight: "160 700",
  variable: "--font-readex",
  preload: false,
  adjustFontFallback: false,
  declarations: [
    { prop: "unicode-range", value: "U+0600-06FF, U+0750-077F, U+FB50-FEFC" },
  ],
});

/**
 * Runs before the first paint, so the window never flashes in the other language or
 * with the sidebar open.
 */
const firstPaintScript = `try{if(localStorage.getItem("${languageStorage.key}")==="ar"){document.documentElement.lang="ar";document.documentElement.dir="rtl"}}catch{}try{var s="${sidebarStorage.collapsed}";if(localStorage.getItem("${sidebarStorage.key}")===s)document.documentElement.dataset.sidebar=s}catch{}`;

export const metadata: Metadata = {
  title: site.name,
  description: site.description,
};

export default function RootLayout({
  children,
}: Readonly<{ children: React.ReactNode }>) {
  return (
    // The script below may change these before React starts.
    <html
      lang="en"
      dir="ltr"
      className={`${figtree.variable} ${readex.variable}`}
      style={motionCssVariables}
      suppressHydrationWarning
    >
      <head>
        <script dangerouslySetInnerHTML={{ __html: firstPaintScript }} />
      </head>
      <body>
        <GradientDefs />
        <AppShell>{children}</AppShell>
      </body>
    </html>
  );
}
