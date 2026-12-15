import { create } from "zustand";

/** What a send was about, for its toast: the selection, the output, or the output of a failure. */
export type RunSendKind = "selection" | "output" | "error";

/** A message for a run whose session is closed, waiting for the user to choose another session. */
interface PendingRunSend {
  runId: string;
  projectId: string;
  runName: string;
  kind: RunSendKind;
  text: string;
}

interface RunSendState {
  pending: PendingRunSend | null;
  ask: (pending: PendingRunSend) => void;
  close: () => void;
}

/** The "Send to which session?" picker (TECHNICAL.md §5, Runs and preview). Pure state. */
export const useRunSendStore = create<RunSendState>()((set) => ({
  pending: null,
  ask: (pending) => {
    set({ pending });
  },
  close: () => {
    set({ pending: null });
  },
}));
