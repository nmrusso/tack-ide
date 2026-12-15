import { create } from "zustand";
import { onSessionClosed } from "@/shared/lib/sessionClosed";
import type { SessionRefusal } from "../../domain/types";

/** Where an inline rename shows: on the session's sidebar item, or on its pane's header. */
type RenameSurface = "sidebar" | "pane";

/**
 * The sessions feature's UI flags, apart from the sessions themselves (`sessionsStore`): the
 * new-session dialog and the inline rename. While shown, both register in the dialog registry
 * (`shared/state/overlays`) that focus restoration (`focusAfterMenu`) asks.
 */
interface SessionsUiState {
  /** The session being renamed inline, and where. */
  renamingId: string | null;
  renameSurface: RenameSurface;
  /** The new-session dialog is open. */
  dialogOpen: boolean;
  /** The project the dialog opened for (its "+" or menu); `null` means the active project. */
  dialogProjectId: string | null;
  /** Why a session started without the dialog was refused, when that opened it. */
  dialogRefusal: SessionRefusal | null;
  startRename: (sessionId: string, surface?: RenameSurface) => void;
  stopRename: () => void;
  /** Opens (for `projectId`, else the active project) or closes the new-session dialog. */
  setDialogOpen: (open: boolean, projectId?: string | null, refusal?: SessionRefusal | null) => void;
}

export const useSessionsUiStore = create<SessionsUiState>()((set) => ({
  renamingId: null,
  renameSurface: "sidebar",
  dialogOpen: false,
  dialogProjectId: null,
  dialogRefusal: null,
  startRename: (sessionId, surface = "sidebar") => {
    set({ renamingId: sessionId, renameSurface: surface });
  },
  stopRename: () => {
    set({ renamingId: null });
  },
  setDialogOpen: (open, projectId = null, refusal = null) => {
    set({ dialogOpen: open, dialogProjectId: open ? projectId : null, dialogRefusal: open ? refusal : null });
  },
}));

// A session that goes is no longer being renamed.
onSessionClosed((sessionId) => {
  if (useSessionsUiStore.getState().renamingId === sessionId) useSessionsUiStore.setState({ renamingId: null });
});
