import type { Metadata } from "next";

import { PageHeader } from "@/components/layout/page-header";
import { DisplayPicker } from "./display-picker";

export const metadata: Metadata = { title: "Displays" };

export default function DisplaysPage() {
  return (
    <>
      <PageHeader page="displays" />
      <DisplayPicker />
    </>
  );
}
