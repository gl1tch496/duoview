"use client";

import { AnimatePresence, motion } from "motion/react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";

import { distance, transitions } from "@/lib/motion";

const GAP = 22;

interface TooltipProps {
  text: string;
  disabled?: boolean;
  children: ReactNode;
}

/**
 * Shows a name beside its trigger, towards the page, on hover and keyboard focus.
 *
 * It is hidden from screen readers, so the trigger needs an accessible name of
 * its own. It renders in <body> because the sidebar clips its content.
 */
export function Tooltip({ text, disabled = false, children }: TooltipProps) {
  const trigger = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState<{
    x: number;
    y: number;
    /** 1 when the page is to the right, and -1 when it is to the left. */
    side: 1 | -1;
  } | null>(null);

  const show = () => {
    const box = trigger.current?.getBoundingClientRect();
    if (!box) return;
    const y = box.top + box.height / 2;
    // The sidebar is on the right in Arabic.
    if (document.documentElement.dir === "rtl") {
      setPosition({ x: window.innerWidth - box.left + GAP, y, side: -1 });
    } else {
      setPosition({ x: box.right + GAP, y, side: 1 });
    }
  };
  const hide = () => setPosition(null);

  const open = position !== null;
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setPosition(null);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open]);

  return (
    <div
      ref={trigger}
      onPointerEnter={show}
      onPointerLeave={hide}
      onPointerDown={hide}
      onFocus={(event) => {
        if (event.target.matches(":focus-visible")) show();
      }}
      onBlur={hide}
    >
      {children}
      {typeof document !== "undefined" &&
        createPortal(
          <AnimatePresence>
            {position && !disabled && (
              <motion.div
                aria-hidden="true"
                className="pointer-events-none fixed z-50 rounded-control border border-line-strong bg-raised px-3 py-1.5 text-sm font-medium whitespace-nowrap text-text"
                style={{
                  insetInlineStart: position.x,
                  top: position.y,
                  y: "-50%",
                }}
                initial={{ opacity: 0, x: -distance.tooltip * position.side }}
                animate={{ opacity: 1, x: 0 }}
                exit={{ opacity: 0 }}
                transition={transitions.tooltip}
              >
                {text}
              </motion.div>
            )}
          </AnimatePresence>,
          document.body,
        )}
    </div>
  );
}
