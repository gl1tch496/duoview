import type { Metadata } from "next";

import { PageHeader } from "@/components/layout/page-header";
import { DevicePanel } from "./device-panel";

export const metadata: Metadata = { title: "Devices" };

export default function DevicesPage() {
  return (
    <>
      <PageHeader page="devices" />
      <DevicePanel />
    </>
  );
}
