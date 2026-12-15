import { useEffect } from "react";
import { loadProviders } from "@/features/providers";
import { registerShortcutHandler, type ShortcutId } from "@/shared/shortcuts";
import { closeActiveSession, openNewSessionDialog, renameActiveSession } from "../actions/sessionActions";
import { activateNextSession, activateSessionAt } from "../actions/workContextActions";
import { followSessionLocations } from "../stores/sessionLocationStore";
import { useSessionsUiStore } from "../stores/sessionsUiStore";
import { useSessionsEvents } from "./useSessionsEvents";

const SLOTS = [1, 2, 3, 4, 5, 6, 7, 8, 9] as const;

/** The session shortcuts and what they do; read the store when pressed, never stale. */
function sessionShortcuts(): [ShortcutId, () => void][] {
  return [
    [
      "session.new",
      () => {
        openNewSessionDialog();
      },
    ],
    ["session.close", closeActiveSession],
    ["session.rename", renameActiveSession],
    [
      "session.next",
      () => {
        activateNextSession(1);
      },
    ],
    [
      "session.previous",
      () => {
        activateNextSession(-1);
      },
    ],
    ...SLOTS.map((n): [ShortcutId, () => void] => [
      `session.goTo${n}`,
      () => {
        activateSessionAt(n - 1);
      },
    ]),
  ];
}

/**
 * App-level wiring of sessions: follows the backend's session changes, loads the open sessions and
 * the providers, keeps where each session works (`sessionLocation`) current, and gives the session
 * shortcuts their actions (not while the new-session dialog is up). Mount once, at the app's root.
 */
export function useSessions(): void {
  const dialogOpen = useSessionsUiStore((s) => s.dialogOpen);

  useEffect(() => followSessionLocations(), []);

  useSessionsEvents();
  useEffect(() => {
    void loadProviders();
  }, []);

  useEffect(() => {
    if (dialogOpen) return;
    const unregister = sessionShortcuts().map(([id, run]) => registerShortcutHandler(id, run));
    return () => {
      for (const stop of unregister) stop();
    };
  }, [dialogOpen]);
}
