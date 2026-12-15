import { create } from "zustand";
import type { PlanView_Serialize } from "@/bindings";
import * as api from "@/features/workflows/adapters/workflowsApi";
import { toWorkflowError } from "../../adapters/workflowError";
import type { WorkflowError } from "../../domain/types";

type PlansIndexStatus = "idle" | "loading" | "ready" | "error";

interface PlansIndexState {
  isOpen: boolean;
  /** The working tree whose repository is listed; `null` when no project is open. */
  root: string | null;
  status: PlansIndexStatus;
  plans: PlanView_Serialize[];
  /** There are more plans than one index holds: some are missing. */
  isCut: boolean;
  error: WorkflowError | null;
  /** Opens the index for the repository of `root` (no project: an empty index that says so). */
  show: (root: string | null) => Promise<void>;
  hide: () => void;
  /** `Ctrl+Shift+L`: opens the index, or closes it when it is open. */
  toggle: (root: string | null) => Promise<void>;
}

const INITIAL = {
  isOpen: false,
  root: null,
  status: "idle",
  plans: [],
  isCut: false,
  error: null,
} satisfies Partial<PlansIndexState>;

export const usePlansIndexStore = create<PlansIndexState>()((set, get) => ({
  ...INITIAL,
  show: async (root) => {
    set({ isOpen: true, root, status: root === null ? "idle" : "loading", plans: [], isCut: false, error: null });
    if (root === null) return;
    try {
      const { plans, isCut } = await api.listPlans(root);
      if (get().isOpen && get().root === root) set({ status: "ready", plans, isCut });
    } catch (error) {
      if (!get().isOpen || get().root !== root) return;
      set({ status: "error", error: toWorkflowError(error, "listing the plans") });
    }
  },
  hide: () => {
    set(INITIAL);
  },
  toggle: async (root) => {
    if (get().isOpen) {
      get().hide();
      return;
    }
    await get().show(root);
  },
}));

/** How many documents a plan opens at most, itself included: each one is a pane. */
export const MAX_PLAN_DOCUMENTS = 50;

/**
 * The documents of `plan`, relative to its worktree: the plan first, then the profile's other
 * existing files in the plan's folder (its feature or ticket folder). When they cannot be listed,
 * just the plan. `isCut`: there are more than it opens, or than the listing holds.
 */
export async function planDocuments(plan: PlanView_Serialize): Promise<{ paths: string[]; isCut: boolean }> {
  const slash = plan.path.lastIndexOf("/");
  const folder = slash < 0 ? "" : plan.path.slice(0, slash + 1);
  try {
    const { artifacts, isCut } = await api.listArtifacts({
      root: plan.worktreePath,
      branch: plan.branch,
      sessionName: null,
      // The plan's folder names its ticket (or feature): resolve the profile's paths with it.
      ...(plan.ticket === null ? {} : { ticket: plan.ticket, feature: plan.ticket }),
    });
    const others = artifacts
      .flatMap((artifact) => artifact.files)
      .filter((file) => file.exists && file.path !== plan.path && file.path.startsWith(folder))
      .map((file) => file.path);
    const paths = [plan.path, ...new Set(others)];
    return { paths: paths.slice(0, MAX_PLAN_DOCUMENTS), isCut: isCut || paths.length > MAX_PLAN_DOCUMENTS };
  } catch (error) {
    console.warn("cannot list the plan's documents", error);
    return { paths: [plan.path], isCut: false };
  }
}
