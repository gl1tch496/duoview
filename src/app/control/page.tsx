import type { Metadata } from "next";

import { PageHeader } from "@/components/layout/page-header";
import { ControlSettings } from "./control-settings";
import { Gestures } from "./gestures";

export const metadata: Metadata = { title: "Control" };

export default function ControlPage() {
  return (
    <>
      <PageHeader page="control" />
      <div className="space-y-4">
        <ControlSettings />
        <Gestures />
      </div>
    </>
  );
}
