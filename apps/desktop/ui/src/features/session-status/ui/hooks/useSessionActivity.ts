import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import * as api from "@/features/session-status/adapters/sessionStatusApi";
import type { ActiveSessionPort } from "@/features/session-status/domain/types";
import { focusNextWaitingSession, followActiveSession } from "@/features/session-status/ui/actions/activeSessionActions";
import { useSubscription } from "@/shared/hooks/useSubscription";
import { useShortcutHandler } from "@/shared/shortcuts";

/**
 * App-level wiring of session activity (R10): reports the active session to the backend whenever
 * the focused pane's session changes, brings a session to the front when its OS notification is
 * clicked, gives `Ctrl+Shift+J` its action and keeps the backend's notification texts (the sessions'
 * and the silent subagents') in the user's language. Statuses themselves live in the sessions store (`useSessions` follows `session-changed`).
 * Mount once, at the app's root; `port` is the active session (`activeSessionPort` from `@/features/sessions`).
 */
export function useSessionActivity(port: ActiveSessionPort): void {
  useEffect(() => followActiveSession(port), [port]);
  useSubscription(() => api.onFocusSession(port.activate));
  useShortcutHandler("session.nextWaiting", () => {
    void focusNextWaitingSession(port);
  });

  const { t, i18n } = useTranslation();
  const language = i18n.resolvedLanguage ?? i18n.language;
  useEffect(() => {
    api
      .setNotificationTexts({
        permission: t("sessionStatus.notification.permission"),
        question: t("sessionStatus.notification.question"),
        planApproval: t("sessionStatus.notification.planApproval"),
        waiting: t("sessionStatus.notification.waiting"),
        finished: t("sessionStatus.notification.finished"),
        silentAgent: t("agents.notification.silent"),
      })
      .catch((error: unknown) => {
        console.warn(`cannot set the notification texts (${language})`, error);
      });
  }, [t, language]);
}
