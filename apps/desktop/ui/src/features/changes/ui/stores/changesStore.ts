import { create } from "zustand";
import type {
  ChangeSetView_Serialize,
  ChangesUpdatedEvent,
  RevisionContentView,
  RepositoryOverviewView_Serialize,
  WorktreeComparisonView_Serialize,
} from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";
import { availableRoots } from "@/features/changes/domain/changeSets";
import { diffDirectories, uncommittedDiff, type DiffSide, type DiffSource } from "@/features/changes/domain/diffSources";
import type { ChangesErrorReason, ChangesView, DiffMode, LoadStatus, OpenDiff } from "@/features/changes/domain/types";
import { toUiError } from "@/shared/adapters/commandError";
import { omitKey } from "@/shared/lib/records";
import { loadPreference, savePreference } from "@/shared/adapters/localPreferences";
import { isInside } from "@/shared/lib/paths";

/** What the store reads; each kind keeps only its latest read's answer. */
type RequestKind = "changes" | "overview" | "comparison" | "diff";

interface ChangesState {
  /** The folder whose changes are shown (the active project root for now). */
  directory: string | null;
  view: ChangesView;

  changes: ChangeSetView_Serialize | null;
  changesStatus: LoadStatus;
  changesError: ChangesErrorReason | null;
  baseBranchError: ChangesErrorReason | null;
  settingBaseBranch: boolean;

  overview: RepositoryOverviewView_Serialize | null;
  overviewStatus: LoadStatus;
  overviewError: ChangesErrorReason | null;

  /** Worktree roots picked to compare. */
  compareLeft: string | null;
  compareRight: string | null;
  comparison: WorktreeComparisonView_Serialize | null;
  comparisonStatus: LoadStatus;
  comparisonError: ChangesErrorReason | null;

  diff: OpenDiff | null;
  diffMode: DiffMode;
  /** Long lines wrap in the diff (remembered on this machine). */
  diffWrap: boolean;

  /**
   * The latest read of each kind: an answer to an older one is dropped. A reset puts them back to
   * 0, which no read carries, so a read from before it writes nothing.
   */
  latest: Readonly<Record<RequestKind, number>>;
  /**
   * The last changes read per folder: switching back to a session shows them at once while they are
   * read again.
   */
  lastChanges: Readonly<Record<string, ChangeSetView_Serialize>>;

  /** Shows the changes of `directory` (`null`: nothing), reading them again. */
  show: (directory: string | null) => void;
  setView: (view: ChangesView) => void;
  loadChanges: () => Promise<void>;
  /** Reads everything shown again (announcing it, so every other view of the worktree reloads too). */
  refresh: () => Promise<void>;
  /** Resolves to whether the base branch was set. */
  setBaseBranch: (branch: string) => Promise<boolean>;
  loadOverview: () => Promise<void>;
  pickCompare: (side: "left" | "right", root: string) => void;
  compare: () => Promise<void>;
  openDiff: (source: DiffSource) => Promise<void>;
  /** Reads the open diff again; what it shows stays until the answer. */
  reloadDiff: () => Promise<void>;
  /**
   * Opens the uncommitted diff of `path` (relative to the worktree root) in the worktree
   * `directory` is in. Resolves to whether the file has uncommitted changes to show.
   */
  openFileDiff: (directory: string, path: string) => Promise<boolean>;
  closeDiff: () => void;
  setDiffMode: (mode: DiffMode) => void;
  setDiffWrap: (wrap: boolean) => void;
  /** The backend says a worktree's changes may be different: reload whatever shows them. */
  handleChangesUpdated: (event: ChangesUpdatedEvent) => void;
}

const EMPTY_DATA = {
  changes: null,
  changesStatus: "idle",
  changesError: null,
  baseBranchError: null,
  settingBaseBranch: false,
  overview: null,
  overviewStatus: "idle",
  overviewError: null,
  compareLeft: null,
  compareRight: null,
  comparison: null,
  comparisonStatus: "idle",
  comparisonError: null,
} satisfies Partial<ChangesState>;

const INITIAL = {
  ...EMPTY_DATA,
  directory: null,
  view: "worktree",
  diff: null,
  diffMode: "split",
  diffWrap: false,
  latest: { changes: 0, overview: 0, comparison: 0, diff: 0 },
  lastChanges: {},
} satisfies Partial<ChangesState>;

/** Where "Wrap lines" is remembered (local storage, every window). */
const WRAP_PREFERENCE = "diffWrap";
const WRAP_VERSION = 1;

function savedDiffWrap(): boolean {
  return loadPreference(WRAP_PREFERENCE, WRAP_VERSION) === true;
}

function toReason(what: string, error: unknown): ChangesErrorReason {
  return toUiError(api.isChangesCommandError, error, `changes: ${what}`).kind;
}

function readSide(side: DiffSide | null): Promise<RevisionContentView> {
  if (!side) return Promise.resolve({ kind: "missing" });
  return api.readFileAtRevision(side.directory, side.path, side.revision);
}

export const useChangesStore = create<ChangesState>()((set, get) => {
  /** Read numbers only grow, so none is ever reused (not even across a reset). */
  let issued = 0;
  /** Starts a read of each kind in `kinds` (or just drops theirs in flight). Returns its number. */
  const begin = (...kinds: RequestKind[]): number => {
    issued += 1;
    const id = issued;
    set((state) => ({ latest: { ...state.latest, ...Object.fromEntries(kinds.map((kind) => [kind, id])) } }));
    return id;
  };
  const isLatest = (kind: RequestKind, id: number) => get().latest[kind] === id;

  const loadDiff = async (source: DiffSource) => {
    const id = begin("diff");
    try {
      const [left, right] = await Promise.all([readSide(source.left), readSide(source.right)]);
      if (!isLatest("diff", id)) return;
      set({ diff: { source, status: "ready", left, right, error: null } });
    } catch (error) {
      if (!isLatest("diff", id)) return;
      set((state) => ({
        diff: state.diff && { ...state.diff, status: "failed", error: toReason("read the diff", error) },
      }));
    }
  };

  return {
    ...INITIAL,
    diffWrap: savedDiffWrap(),
    show: (directory) => {
      if (directory !== get().directory) {
        begin("changes", "overview", "comparison");
        const cached = directory === null ? undefined : get().lastChanges[directory];
        set({ ...EMPTY_DATA, directory, ...(cached ? { changes: cached, changesStatus: "ready" as const } : {}) });
      }
      if (directory === null) return;
      void get().loadChanges();
      if (get().view !== "worktree") void get().loadOverview();
    },
    setView: (view) => {
      set({ view });
      if (view !== "worktree" && get().overviewStatus === "idle") void get().loadOverview();
    },
    loadChanges: async () => {
      const directory = get().directory;
      if (directory === null) return;
      const id = begin("changes");
      set({ changesStatus: "loading" });
      try {
        const changes = await api.listChanges(directory);
        if (!isLatest("changes", id)) return;
        set((state) => ({
          changes,
          changesStatus: "ready",
          changesError: null,
          lastChanges: { ...state.lastChanges, [directory]: changes },
        }));
      } catch (error) {
        if (!isLatest("changes", id)) return;
        set((state) => ({
          changes: null,
          changesStatus: "failed",
          changesError: toReason("list the changes", error),
          lastChanges: omitKey(state.lastChanges, directory),
        }));
      }
    },
    refresh: async () => {
      const { directory, changes } = get();
      if (directory === null) return;
      if (changes === null) {
        // Outside git (or failed): there is nothing to announce, so read it again here.
        await get().loadChanges();
        return;
      }
      try {
        await api.refreshChanges(directory);
      } catch (error) {
        toReason("announce a refresh", error);
        await get().loadChanges();
      }
    },
    setBaseBranch: async (branch) => {
      const directory = get().directory;
      if (directory === null || get().settingBaseBranch) return false;
      set({ settingBaseBranch: true, baseBranchError: null });
      try {
        await api.setBaseBranch(directory, branch);
        await get().loadChanges();
        return true;
      } catch (error) {
        set({ baseBranchError: toReason("set the base branch", error) });
        return false;
      } finally {
        set({ settingBaseBranch: false });
      }
    },
    loadOverview: async () => {
      const directory = get().directory;
      if (directory === null) return;
      const id = begin("overview");
      set({ overviewStatus: "loading" });
      try {
        const overview = await api.listWorktreeChanges(directory);
        if (!isLatest("overview", id)) return;
        set((state) => {
          const roots = availableRoots(overview);
          const own = state.changes?.root;
          const left =
            state.compareLeft !== null && roots.includes(state.compareLeft)
              ? state.compareLeft
              : (roots.find((r) => r === own) ?? roots[0] ?? null);
          const right =
            state.compareRight !== null && roots.includes(state.compareRight)
              ? state.compareRight
              : (roots.find((r) => r !== left) ?? null);
          return {
            overview,
            overviewStatus: "ready",
            overviewError: null,
            compareLeft: left,
            compareRight: right,
          };
        });
      } catch (error) {
        if (!isLatest("overview", id)) return;
        set({ overview: null, overviewStatus: "failed", overviewError: toReason("list the worktrees", error) });
      }
    },
    pickCompare: (side, root) => {
      begin("comparison");
      set({
        ...(side === "left" ? { compareLeft: root } : { compareRight: root }),
        comparison: null,
        comparisonStatus: "idle",
        comparisonError: null,
      });
    },
    compare: async () => {
      const { compareLeft: left, compareRight: right } = get();
      if (left === null || right === null || left === right) return;
      const id = begin("comparison");
      set({ comparisonStatus: "loading" });
      try {
        const comparison = await api.compareWorktrees(left, right);
        if (!isLatest("comparison", id)) return;
        set({ comparison, comparisonStatus: "ready", comparisonError: null });
      } catch (error) {
        if (!isLatest("comparison", id)) return;
        set({
          comparison: null,
          comparisonStatus: "failed",
          comparisonError: toReason("compare the worktrees", error),
        });
      }
    },
    openDiff: async (source) => {
      set({ diff: { source, status: "loading", left: null, right: null, error: null } });
      await loadDiff(source);
    },
    reloadDiff: async () => {
      const { diff } = get();
      if (!diff) return;
      set({ diff: { ...diff, status: "loading" } });
      await loadDiff(diff.source);
    },
    openFileDiff: async (directory, path) => {
      let changes: ChangeSetView_Serialize;
      try {
        changes = await api.listChanges(directory);
      } catch (error) {
        toReason("list the changes", error);
        return false;
      }
      const file = changes.uncommitted.find((f) => f.path === path);
      if (!file) return false;
      await get().openDiff(uncommittedDiff(changes, file));
      return true;
    },
    closeDiff: () => {
      begin("diff");
      set({ diff: null });
    },
    setDiffMode: (mode) => {
      set({ diffMode: mode });
    },
    setDiffWrap: (wrap) => {
      set({ diffWrap: wrap });
      savePreference(WRAP_PREFERENCE, WRAP_VERSION, wrap);
    },
    handleChangesUpdated: ({ root, repository }) => {
      const { directory, changes, overview, comparison, diff } = get();
      // Not read yet (or failed): the announcement is about it when the folder is in that worktree.
      const unread = changes === null && directory !== null && isInside(root, directory);
      if (changes?.root === root || unread) void get().loadChanges();
      if (overview?.repository === repository) void get().loadOverview();
      if (comparison && (comparison.left.root === root || comparison.right.root === root)) {
        void get().compare();
      }
      if (diff && diffDirectories(diff.source).includes(root)) void get().reloadDiff();
    },
  };
});
