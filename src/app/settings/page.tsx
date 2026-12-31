import type { Metadata } from "next";

import { PageHeader } from "@/components/layout/page-header";
import { AppInfoCard } from "./app-info-card";
import { LanguageSettings } from "./language-settings";
import { PhoneSettings } from "./phone-settings";

export const metadata: Metadata = { title: "Settings" };

export default function SettingsPage() {
  return (
    <>
      <PageHeader page="settings" />
      <div className="space-y-4">
        <LanguageSettings />
        <PhoneSettings />
        <AppInfoCard />
      </div>
    </>
  );
}
