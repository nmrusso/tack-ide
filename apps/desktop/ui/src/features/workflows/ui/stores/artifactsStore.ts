import { create } from "zustand";
import type {
  ArtifactsChangedEvent,
  ArtifactView_Serialize,
  SessionWorkflowView_Serialize,
  TaskListView_Serialize,
  WorkflowFeaturesView_Serialize,
} from "@/bindings";
import { filterRecord, omitKey } from "@/shared/lib/records";
import { holdKey, releaseHolder, type Holders } from "@/shared/lib/resource";
import { onSessionClosed } from "@/shared/lib/sessionClosed";
import * as api from "@/features/workflows/adapters/workflowsApi";
import { toWorkflowError as toError } from "../../adapters/workflowError";
import { taskListFiles } from "../../domain/taskLists";
import type { WorkflowError, WorkflowLocation } from "../../domain/types";

/**
 * `noProfile`: the working tree has no profile (none set up, or Off: offer Project settings →
 * Artifacts). `error`: the workflow cannot be shown (invalid or newer profile, git…), see `error`.
 */
type ArtifactsStatus = "idle" | "loading" | "ready" | "noProfile" | "error";

export interface OpenDocument {
  path: string;
  status: "loading" | "ready" | "error";
  /** The last text read (kept while it reloads). */
  content: string | null;
  error: WorkflowError | null;
}

/** Where a session works, beyond its working tree: the branch and session name variables resolve with. */
interface ArtifactsScope {
  /** `null` = the branch checked out at the root. */
  branch: string | null;
  sessionName: string | null;
}

const NO_SCOPE: ArtifactsScope = { branch: null, sessionName: null };

/**
 * How long the panel shows "Loading" before it says the backend is taking too long (status `error`,
 * kind `timeout`, with Try again). The load keeps going: if it answers later, it is shown.
 */
export const LOADING_TIMEOUT_MS = 15_000;

/** How many files and tasks the places left keep together; past it, the ones left longest ago are read again. */
export const KEPT_ROWS = 100_000;

/** What a place showed when last left (switching back to a session shows it at once). */
type Snapshot = Pick<
  ArtifactsState,
  | "status"
  | "workflow"
  | "artifacts"
  | "isCut"
  | "taskLists"
  | "taskListsCut"
  | "error"
  | "features"
  | "pickedFeature"
  | "pickedTicket"
>;

interface ArtifactsState {
  /** The working tree shown; `null` when the panel is closed. */
  root: string | null;
  /** The branch and session name of what is shown. */
  scope: ArtifactsScope;
  /** The session whose work context is shown (`null`: none). */
  holder: string | null;
  status: ArtifactsStatus;
  workflow: SessionWorkflowView_Serialize | null;
  artifacts: ArtifactView_Serialize[];
  /** There is more than one listing holds: some files are missing from `artifacts`, or have no progress. */
  isCut: boolean;
  /** The task lists that could be read, in profile order. */
  taskLists: TaskListView_Serialize[];
  /** There is more than one answer holds: the last task lists, or tasks of some, are missing. */
  taskListsCut: boolean;
  error: WorkflowError | null;
  /** The working tree could not be watched: the panel does not update by itself. */
  watchFailed: boolean;
  openDocument: OpenDocument | null;
  /** The feature folders of the profile (the header's picker); `null` until read or when unreadable. */
  features: WorkflowFeaturesView_Serialize | null;
  /** The feature folder picked in the header; `null` = the profile's rule decides. */
  pickedFeature: string | null;
  /** The ticket picked in the header (one of `workflow.ticketCandidates`); `null` = detected. */
  pickedTicket: string | null;
  /** What each place showed when last left, by place key. */
  snapshots: Readonly<Record<string, Snapshot>>;
  /** The sessions each place was shown for: a place only closed sessions used is forgotten. */
  holders: Holders;
  /**
   * Shows `root`'s artifacts (for a session's branch and name) and follows them, for `holder`'s work
   * context (`null`: no session). What was shown last time for the same place shows at once while
   * it is read again.
   */
  open: (root: string, scope?: ArtifactsScope, holder?: string | null) => Promise<void>;
  /** Stops following the shown working tree and forgets it. */
  close: () => void;
  /** Reads everything again (without going back to `loading`). */
  refresh: () => Promise<void>;
  /** `ArtifactsChanged` from the backend: refetch if it is about the shown working tree. */
  handleChanged: (event: ArtifactsChangedEvent) => void;
  /** Opens a document (closing the one open), or closes it if it is the open one. */
  toggleDocument: (path: string) => Promise<void>;
  /** Resolves every path with feature folder `name` (`null`: back to the profile's rule), then reloads. */
  pickFeature: (name: string | null) => Promise<void>;
  /** Resolves every path with ticket `id` (`null`: back to the detected one), then reloads. */
  pickTicket: (id: string | null) => Promise<void>;
  /** A session closed: what its places showed goes (the one shown, once the panel leaves it). */
  forget: (sessionId: string) => void;
}

const NO_TASK_LISTS = { taskLists: [], taskListsCut: false } satisfies Partial<ArtifactsState>;

const NO_ARTIFACTS = { artifacts: [], isCut: false, ...NO_TASK_LISTS } satisfies Partial<ArtifactsState>;

/** What the panel shows when closed (the kept snapshots aside). */
const CLOSED = {
  root: null,
  scope: NO_SCOPE,
  holder: null,
  status: "idle",
  workflow: null,
  ...NO_ARTIFACTS,
  error: null,
  watchFailed: false,
  openDocument: null,
  features: null,
  pickedFeature: null,
  pickedTicket: null,
} satisfies Partial<ArtifactsState>;

function locationOf(
  root: string,
  scope: ArtifactsScope,
  feature: string | null,
  ticket: string | null = null,
): WorkflowLocation {
  return {
    root,
    ...scope,
    ...(feature === null ? {} : { feature }),
    ...(ticket === null ? {} : { ticket }),
  };
}

function snapshotOf(state: Snapshot): Snapshot {
  const { status, workflow, artifacts, isCut, taskLists, taskListsCut } = state;
  const { error, features, pickedFeature, pickedTicket } = state;
  return { status, workflow, artifacts, isCut, taskLists, taskListsCut, error, features, pickedFeature, pickedTicket };
}

/** The files and tasks a snapshot holds. */
function rowsIn({ artifacts, taskLists }: Snapshot): number {
  return (
    artifacts.reduce((rows, artifact) => rows + artifact.files.length, 0) +
    taskLists.reduce((rows, list) => rows + list.tasks.length, 0)
  );
}

/** `snapshots` with `snapshot` as the one left last, without the oldest ones past `KEPT_ROWS` (never the last). */
function keepSnapshot(snapshots: ArtifactsState["snapshots"], key: string, snapshot: Snapshot): ArtifactsState["snapshots"] {
  const kept: [string, Snapshot][] = [[key, snapshot]];
  let rows = rowsIn(snapshot);
  for (const [other, older] of Object.entries(omitKey(snapshots, key)).reverse()) {
    rows += rowsIn(older);
    if (rows > KEPT_ROWS) break;
    kept.push([other, older]);
  }
  return Object.fromEntries(kept.reverse());
}

function scopeKey(root: string, scope: ArtifactsScope): string {
  return [root, scope.branch ?? "", scope.sessionName ?? ""].join("\n");
}

/** Every task list of `artifacts`, in one call. When it fails none is there, which the panel shows as not read. */
async function readTaskLists(
  location: WorkflowLocation,
  artifacts: readonly ArtifactView_Serialize[],
): Promise<Pick<ArtifactsState, "taskLists" | "taskListsCut">> {
  const files = taskListFiles(artifacts);
  if (files.length === 0) return NO_TASK_LISTS;
  try {
    const { lists, isCut } = await api.readTaskLists(location, files);
    return { taskLists: lists, taskListsCut: isCut };
  } catch (error) {
    toError(error, "reading the task lists");
    return NO_TASK_LISTS;
  }
}

export const useArtifactsStore = create<ArtifactsState>()((set, get) => {
  /** Bumped by every refresh and by close: only the latest refresh may write its answers. */
  let generation = 0;
  /** What the watch was last set up for (`status:branch:feature:ticket`); a change re-watches the root. */
  let watchedKey: string | null = null;
  /** The generation of the refresh still running, if any. */
  let running: number | null = null;
  /** A change arrived while a refresh was running: read once more when it ends (not instead of it). */
  let again = false;
  /** Ends a first load that takes too long (`LOADING_TIMEOUT_MS`). */
  let loadingTimer: ReturnType<typeof setTimeout> | null = null;

  const stopLoadingTimer = () => {
    if (loadingTimer !== null) clearTimeout(loadingTimer);
    loadingTimer = null;
  };

  const startLoadingTimer = (root: string) => {
    stopLoadingTimer();
    loadingTimer = setTimeout(() => {
      loadingTimer = null;
      if (get().root !== root || get().status !== "loading") return;
      set({ status: "error", error: { kind: "timeout", message: "" } });
    }, LOADING_TIMEOUT_MS);
  };

  const isCurrent = (ticket: number, root: string) => ticket === generation && get().root === root;

  const watch = async (root: string, ticket: number) => {
    const { status, workflow, pickedFeature } = get();
    const ticketId = workflow?.ticket?.id ?? null;
    const key = `${status}:${workflow?.branch ?? ""}:${pickedFeature ?? ""}:${ticketId ?? ""}`;
    if (key === watchedKey) return;
    // Claimed before the call so a concurrent refresh does not watch twice; given back on failure
    // so Try again (or any later refresh) watches again.
    watchedKey = key;
    try {
      await api.watchArtifacts(locationOf(root, get().scope, pickedFeature, ticketId));
      if (isCurrent(ticket, root)) set({ watchFailed: false });
    } catch (error) {
      toError(error, "watching");
      if (watchedKey === key) watchedKey = null;
      if (isCurrent(ticket, root)) set({ watchFailed: true });
    }
  };

  const reloadDocument = async (root: string, path: string) => {
    try {
      const document = await api.readDocument(root, path);
      if (get().root !== root || get().openDocument?.path !== path) return;
      set({ openDocument: { path, status: "ready", content: document.content, error: null } });
    } catch (error) {
      if (get().root !== root || get().openDocument?.path !== path) return;
      set((state) => ({
        openDocument: {
          path,
          status: "error",
          content: state.openDocument?.content ?? null,
          error: toError(error, `reading ${path}`),
        },
      }));
    }
  };

  const refresh = async () => {
    const root = get().root;
    if (root === null) return;
    generation += 1;
    const ticket = generation;
    running = ticket;
    const { scope, pickedFeature, pickedTicket } = get();
    const location = locationOf(root, scope, pickedFeature);
    try {
      const workflow = await api.resolveWorkflow(locationOf(root, scope, pickedFeature, pickedTicket));
      if (!isCurrent(ticket, root)) return;
      if (workflow.profile === null) {
        set({ status: "noProfile", workflow, ...NO_ARTIFACTS, error: null, features: null });
      } else {
        // The reads carry the ticket just resolved: the backend need not work it out again.
        const resolved = locationOf(root, scope, pickedFeature, workflow.ticket?.id ?? null);
        const [{ artifacts, isCut }, features] = await Promise.all([
          api.listArtifacts(resolved),
          api.listFeatures(location).catch((error: unknown) => {
            toError(error, "listing the feature folders");
            return null;
          }),
        ]);
        if (!isCurrent(ticket, root)) return;
        const read = await readTaskLists(resolved, artifacts);
        if (!isCurrent(ticket, root)) return;
        set({ status: "ready", workflow, artifacts, isCut, ...read, error: null, features });
      }
    } catch (error) {
      if (!isCurrent(ticket, root)) return;
      const failure = toError(error, "loading the workflow");
      if (failure.kind === "noProfile") {
        set({ status: "noProfile", ...NO_ARTIFACTS, error: null });
      } else {
        set({ status: "error", workflow: null, ...NO_ARTIFACTS, error: failure });
      }
    }
    if (isCurrent(ticket, root)) stopLoadingTimer();
    const openPath = get().openDocument?.path;
    await Promise.all([
      watch(root, ticket),
      openPath === undefined ? Promise.resolve() : reloadDocument(root, openPath),
    ]);
    if (running === ticket) running = null;
    if (again && isCurrent(ticket, root)) {
      again = false;
      await refresh();
    }
  };

  return {
    ...CLOSED,
    snapshots: {},
    holders: {},
    open: async (root, scope = NO_SCOPE, holder = null) => {
      const same = get().root === root && scopeKey(root, get().scope) === scopeKey(root, scope);
      if (get().root !== null && !same) get().close();
      // Without a profile nothing changes until the profile does (`artifacts-changed` says so).
      if (same && get().status === "noProfile") return;
      if (same && get().status !== "idle") return refresh();
      watchedKey = null;
      const key = scopeKey(root, scope);
      const snapshot = get().snapshots[key];
      set((state) => ({
        ...CLOSED,
        root,
        scope,
        holder,
        status: "loading",
        ...snapshot,
        holders: holder === null ? state.holders : holdKey(state.holders, key, holder),
      }));
      if (get().status === "loading") startLoadingTimer(root);
      await refresh();
    },
    close: () => {
      const shown = get();
      const { root, status } = shown;
      const key = root === null ? null : scopeKey(root, shown.scope);
      // A place shown for a session that closed meanwhile is nobody's: nothing is kept of it.
      const kept = key !== null && (shown.holder === null || (shown.holders[key]?.length ?? 0) > 0);
      if (kept && status !== "idle" && status !== "loading") {
        const snapshot = snapshotOf(shown);
        set((state) => ({ snapshots: keepSnapshot(state.snapshots, key, snapshot) }));
      }
      generation += 1;
      watchedKey = null;
      running = null;
      again = false;
      stopLoadingTimer();
      set(CLOSED);
      if (root === null) return;
      api.unwatchArtifacts(root).catch((error: unknown) => {
        toError(error, "unwatching");
      });
    },
    refresh,
    handleChanged: (event) => {
      if (event.root !== get().root) return;
      // No paths: the project's setting changed in the app, so what is watched may have too.
      if (event.paths.length === 0) watchedKey = null;
      // A load in progress is not thrown away (on a large tree, changes could keep it from ever
      // ending): it ends, then everything is read once more.
      if (running === generation) {
        again = true;
        return;
      }
      void refresh();
    },
    toggleDocument: async (path) => {
      const root = get().root;
      if (root === null) return;
      if (get().openDocument?.path === path) {
        set({ openDocument: null });
        return;
      }
      set({ openDocument: { path, status: "loading", content: null, error: null } });
      await reloadDocument(root, path);
    },
    pickFeature: async (name) => {
      if (get().root === null || get().pickedFeature === name) return;
      set({ pickedFeature: name, openDocument: null });
      await refresh();
    },
    pickTicket: async (id) => {
      if (get().root === null || get().pickedTicket === id) return;
      set({ pickedTicket: id, openDocument: null });
      await refresh();
    },
    forget: (sessionId) => {
      const { holders, freed } = releaseHolder(get().holders, sessionId);
      const gone = new Set(freed);
      set((state) => ({ holders, snapshots: filterRecord(state.snapshots, (_, key) => !gone.has(key)) }));
    },
  };
});

onSessionClosed((sessionId) => {
  useArtifactsStore.getState().forget(sessionId);
});
