"use client";

import { Card } from "@/components/ui/card";
import { Details } from "@/components/ui/details";
import { useMessages } from "@/hooks/use-language";

export function Gestures() {
  const { control: text } = useMessages();
  const groups = [
    {
      title: text.onPicture,
      rows: [
        { label: text.tap, value: text.clickThere },
        { label: text.drag, value: text.dragging },
        { label: text.hold, value: text.rightClick },
        { label: text.twoFingers, value: text.scroll },
      ],
    },
    {
      title: text.asTrackpad,
      rows: [
        { label: text.slide, value: text.move },
        { label: text.tap, value: text.click },
        { label: text.tapSlide, value: text.dragging },
        { label: text.twoTap, value: text.rightClick },
        { label: text.twoSlide, value: text.scroll },
      ],
    },
  ];

  return groups.map(({ title, rows }) => (
    <Card key={title}>
      <h2 className="border-b border-line px-6 py-4 font-semibold">{title}</h2>
      <Details rows={rows} />
    </Card>
  ));
}
