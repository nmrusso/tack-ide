import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { StatusBar as StatusBarView } from "@/shared/ui/organisms/status-bar";

/**
 * The window's bottom bar (the `StatusBar` organism) with its texts in the user's language. What it
 * shows is the composition root's: `session` (provider, name, status, subagents, branch, folder;
 * without it, "No active session"), `status` (the backend's state), `start` (the sidebar's toggle),
 * `end` (inbox, language, settings, the side panel's toggle).
 */
export function StatusBar({
  session,
  status,
  start,
  end,
}: {
  session?: ReactNode;
  status?: ReactNode;
  start?: ReactNode;
  end?: ReactNode;
}) {
  const { t } = useTranslation();
  return (
    <StatusBarView
      label={t("layout.statusBar.label")}
      start={start}
      session={session ?? t("layout.statusBar.noSession")}
      status={status}
      end={end}
    />
  );
}
