"use client";

import { AnimatePresence, MotionConfig, motion } from "motion/react";
import { usePathname } from "next/navigation";
import type { ReactNode } from "react";

import { ApprovalDialog } from "@/components/connection/approval-dialog";
import { useSavedLanguage } from "@/hooks/use-language";
import { useStatus } from "@/hooks/use-status";
import { useStreaks } from "@/hooks/use-streaks";
import { distance, transitions } from "@/lib/motion";
import { Sidebar } from "./sidebar";
import { Streaks } from "@/components/ui/streaks";

export function AppShell({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  useStreaks();
  useSavedLanguage(useStatus().settings?.language);

  return (
    <MotionConfig reducedMotion="user">
      <div className="relative h-full">
        <Streaks className="streaks-frame streaks-late fixed inset-0 -z-10" />
        <Sidebar />
        <ApprovalDialog />
        <main className="page-frame h-full overflow-y-auto">
          <div>
            {/* initial={false} keeps the first page visible while React starts. */}
            <AnimatePresence initial={false}>
              <motion.div
                key={pathname}
                className="mx-auto max-w-3xl px-10 py-10"
                initial={{ opacity: 0, y: distance.page }}
                animate={{ opacity: 1, y: 0 }}
                transition={transitions.page}
              >
                {children}
              </motion.div>
            </AnimatePresence>
          </div>
        </main>
      </div>
    </MotionConfig>
  );
}
