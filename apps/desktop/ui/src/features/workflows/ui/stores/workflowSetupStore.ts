import { create } from "zustand";
import type { WorkflowPresetView, WorkflowProfileDraft_Serialize, WorkflowSetupView_Serialize } from "@/bindings";
import * as api from "@/features/workflows/adapters/workflowsApi";
import { toWorkflowError } from "../../adapters/workflowError";
import type { WorkflowError } from "../../domain/types";

/** What is saved as the project's workflow: a bundled preset, or a profile of the user's own. */
type WorkflowChoice = { preset: WorkflowPresetView } | { profile: WorkflowProfileDraft_Serialize };

/** The action running (one at a time). */
export type WorkflowSetupAction = "save" | "off" | "export";

interface WorkflowSetupState {
  /** The project shown (Project settings → Artifacts); `null` when the page is closed. */
  projectId: string | null;
  status: "idle" | "loading" | "ready" | "error";
  setup: WorkflowSetupView_Serialize | null;
  /** Bumped by every setup the backend answers (the form starts over from it). */
  revision: number;
  loadError: WorkflowError | null;
  busy: WorkflowSetupAction | null;
  /** Why the last action was refused. */
  actionError: WorkflowError | null;
  load: (projectId: string) => Promise<void>;
  /** Stores `choice` in the app. Resolves to whether it was saved. */
  save: (choice: WorkflowChoice) => Promise<boolean>;
  /** Off (`true`), or back to the detected convention (`false`). */
  setOff: (off: boolean) => Promise<boolean>;
  /** Writes the profile in effect to `.tack/workflow.toml`. */
  exportToRepo: () => Promise<boolean>;
  close: () => void;
}

const INITIAL = {
  projectId: null,
  status: "idle",
  setup: null,
  revision: 0,
  loadError: null,
  busy: null,
  actionError: null,
} satisfies Partial<WorkflowSetupState>;

export const useWorkflowSetupStore = create<WorkflowSetupState>()((set, get) => {
  /** Bumped by every load and by close: only the latest may write its answer. */
  let generation = 0;

  const run = async (
    action: WorkflowSetupAction,
    call: (projectId: string) => Promise<WorkflowSetupView_Serialize>,
  ): Promise<boolean> => {
    const { projectId, busy } = get();
    if (projectId === null || busy !== null) return false;
    const ticket = generation;
    set({ busy: action, actionError: null });
    try {
      const setup = await call(projectId);
      if (ticket !== generation) return false;
      set((state) => ({ setup, status: "ready", busy: null, revision: state.revision + 1 }));
      return true;
    } catch (error) {
      if (ticket !== generation) return false;
      set({ busy: null, actionError: toWorkflowError(error, action) });
      return false;
    }
  };

  return {
    ...INITIAL,
    load: async (projectId) => {
      generation += 1;
      const ticket = generation;
      set({ ...INITIAL, projectId, status: "loading", revision: get().revision });
      try {
        const setup = await api.getSetup(projectId);
        if (ticket !== generation) return;
        set((state) => ({ setup, status: "ready", revision: state.revision + 1 }));
      } catch (error) {
        if (ticket !== generation) return;
        set({ status: "error", loadError: toWorkflowError(error, "reading the workflow setup") });
      }
    },
    save: (choice) =>
      run("save", (projectId) =>
        "preset" in choice ? api.savePreset(projectId, choice.preset) : api.saveCustomProfile(projectId, choice.profile),
      ),
    setOff: (off) =>
      run("off", (projectId) => api.setOff(projectId, off)),
    exportToRepo: () => run("export", (projectId) => api.exportToRepo(projectId)),
    close: () => {
      generation += 1;
      set({ ...INITIAL, revision: get().revision });
    },
  };
});
