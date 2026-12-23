import { create } from "zustand";
import type { DirectoryEntryView, EntryKindView, EntryView } from "@/bindings";
import * as api from "@/features/files/adapters/filesApi";
import { DEFAULT_VISIBILITY, loadVisibility, saveVisibility } from "@/features/files/adapters/visibilityStorage";
import { isInside, parentOf, relativeTo, renamedPath } from "@/shared/lib/paths";
import { omitKey } from "@/shared/lib/records";
import { toUiError } from "@/shared/adapters/commandError";
import { isGitEntry, withoutSubtree, type TreeListings } from "../../domain/fileTree";
import type { FilesError } from "../../domain/types";

/** What a context's tree looked like when it was left. */
interface TreeSnapshot {
  root: string;
  children: TreeListings;
  expanded: readonly string[];
  changesCollapsed: readonly string[];
  selected: string | null;
}

interface FileTreeState {
  /** The folder the tree shows (absolute, canonical). `null` until a root is set. */
  root: string | null;
  /** Whose tree this is (a session, a project): its expanded folders are remembered under it. */
  contextKey: string | null;
  /** Whose show/hide toggles apply (the project): remembered under it, across runs. */
  visibilityKey: string | null;
  /** Dot-files are listed (default). `.git` never is. */
  showHidden: boolean;
  /** Git-ignored entries are listed, dimmed (default). */
  showIgnored: boolean;
  /** Only the files with changes are shown: `expand` and `collapse` are then about `changesCollapsed`. */
  onlyChanges: boolean;
  /** Entries of every folder loaded so far, by folder path. Lazy: a folder loads when first expanded. */
  children: TreeListings;
  /** Expanded folders (paths). */
  expanded: readonly string[];
  /** Folders collapsed while only changes are shown, where every folder starts expanded. */
  changesCollapsed: readonly string[];
  /** Folders whose listing is in flight. */
  loading: readonly string[];
  selected: string | null;
  error: FilesError | null;
  /** What each context's tree looked like when it was left, by context key. */
  snapshots: Readonly<Record<string, TreeSnapshot>>;
  /**
   * Shows a root for a context (TECHNICAL.md §5, per-session context). The context's tree as it was
   * left (expanded folders, selection, listings) shows at once and is listed again; a context seen
   * for the first time (or at another root) starts collapsed. `contextKey` defaults to the root.
   * `visibilityKey` (the project) brings its remembered show/hide toggles; without it they stay.
   */
  setRoot: (root: string | null, contextKey?: string, visibilityKey?: string) => Promise<void>;
  toggleExpanded: (path: string) => Promise<void>;
  expand: (path: string) => Promise<void>;
  collapse: (path: string) => void;
  setShowHidden: (show: boolean) => Promise<void>;
  setShowIgnored: (show: boolean) => Promise<void>;
  /** Shows only the changes, every folder expanded, or the full tree again as it was. */
  setOnlyChanges: (only: boolean) => void;
  select: (path: string | null) => void;
  /** Re-lists the loaded folders a batch of changed paths touches (all of them when the root is one). */
  refreshPaths: (paths: readonly string[]) => Promise<void>;
  create: (parent: string, name: string, kind: EntryKindView) => Promise<EntryView | null>;
  rename: (path: string, newName: string) => Promise<EntryView | null>;
  move: (path: string, targetDir: string) => Promise<EntryView | null>;
  duplicate: (path: string) => Promise<EntryView | null>;
  /** Moves an entry to the system trash. */
  remove: (path: string) => Promise<boolean>;
  reveal: (path: string) => Promise<void>;
  copyPath: (path: string, relative: boolean) => Promise<void>;
  dismissError: () => void;
}

const INITIAL = {
  root: null,
  contextKey: null,
  visibilityKey: null,
  showHidden: DEFAULT_VISIBILITY.showHidden,
  showIgnored: DEFAULT_VISIBILITY.showIgnored,
  onlyChanges: DEFAULT_VISIBILITY.onlyChanges,
  children: {},
  expanded: [],
  changesCollapsed: [],
  loading: [],
  selected: null,
  error: null,
} satisfies Partial<FileTreeState>;

function toError(error: unknown, path: string | null): FilesError {
  return { kind: toUiError(api.isFilesCommandError, error, "files: the action").kind, path };
}

const isNotFound = (error: unknown) => api.isFilesCommandError(error) && error.kind === "notFound";

/** A context is gone (its session closed): its tree is not remembered any more. */
export function forgetTreeContext(contextKey: string): void {
  useFileTreeStore.setState((state) => ({ snapshots: omitKey(state.snapshots, contextKey) }));
}

export const useFileTreeStore = create<FileTreeState>()((set, get) => {
  /** Bumped on every root change: answers for an older root are dropped. */
  let generation = 0;

  const visibility = () => ({ showHidden: get().showHidden, showIgnored: get().showIgnored });
  /** The toggles are remembered for the project the tree belongs to. */
  const remember = () => {
    const { visibilityKey } = get();
    if (visibilityKey !== null) saveVisibility(visibilityKey, { ...visibility(), onlyChanges: get().onlyChanges });
  };

  /** Lists one folder. A vanished folder is forgotten (with its subtree); other failures are reported. */
  const load = async (folder: string): Promise<void> => {
    const { root } = get();
    if (!root) return;
    const mine = generation;
    /** The root changed meanwhile (or the store was reset): the answer is not this tree's. */
    const stale = () => mine !== generation || get().root !== root;
    set((state) => ({ loading: [...state.loading.filter((p) => p !== folder), folder] }));
    try {
      const listed = await api.listDirectory(root, folder, visibility());
      if (stale()) return;
      const entries = listed.filter((entry) => !isGitEntry(entry.path));
      set((state) => ({ children: { ...state.children, [folder]: entries } }));
    } catch (error) {
      if (stale()) return;
      if (isNotFound(error) && folder !== root) {
        set((state) => ({
          children: withoutSubtree(state.children, folder),
          expanded: state.expanded.filter((p) => !isInside(folder, p)),
        }));
      } else {
        set({ error: toError(error, folder) });
      }
    } finally {
      if (!stale()) set((state) => ({ loading: state.loading.filter((p) => p !== folder) }));
    }
  };

  const reloadLoaded = async (folders?: readonly string[]): Promise<void> => {
    await Promise.all((folders ?? Object.keys(get().children)).map(load));
  };

  /** Runs a backend operation; on failure records the error and resolves to `null`. */
  const attempt = async <T>(path: string, operation: (root: string) => Promise<T>): Promise<T | null> => {
    const { root } = get();
    if (!root) return null;
    set({ error: null });
    try {
      return await operation(root);
    } catch (error) {
      set({ error: toError(error, path) });
      return null;
    }
  };

  /** After a rename or move: what was under `from` (expanded, loaded, selected) is now under `to`. */
  const carry = (from: string, to: string) => {
    set((state) => {
      const children: Record<string, readonly DirectoryEntryView[]> = {};
      for (const [folder, entries] of Object.entries(state.children)) {
        const moved = renamedPath(folder, from, to);
        if (!moved) children[folder] = entries;
      }
      return {
        children,
        expanded: state.expanded.map((p) => renamedPath(p, from, to) ?? p),
        changesCollapsed: state.changesCollapsed.map((p) => renamedPath(p, from, to) ?? p),
        selected: to,
      };
    });
  };

  return {
    ...INITIAL,
    snapshots: {},
    setRoot: async (root, contextKey = root ?? undefined, visibilityKey) => {
      const current = get();
      const key = visibilityKey ?? current.visibilityKey;
      const visible =
        visibilityKey === undefined || visibilityKey === current.visibilityKey
          ? { showHidden: current.showHidden, showIgnored: current.showIgnored, onlyChanges: current.onlyChanges }
          : loadVisibility(visibilityKey);
      let { snapshots } = current;
      if (current.root && current.contextKey) {
        const { children, expanded, changesCollapsed, selected } = current;
        const left = { root: current.root, children, expanded, changesCollapsed, selected };
        snapshots = { ...snapshots, [current.contextKey]: left };
      }
      generation += 1;
      const context = contextKey ?? null;
      const snapshot = context === null ? undefined : snapshots[context];
      const kept = snapshot?.root === root ? snapshot : undefined;
      set({ ...INITIAL, ...visible, visibilityKey: key, root, contextKey: context, ...kept, snapshots });
      if (!root) return;
      // Everything it shows, not only what had been listed: an answer still on its way when the root was
      // set again is dropped, the root's own included.
      await reloadLoaded([...new Set([root, ...Object.keys(kept?.children ?? {}), ...(kept?.expanded ?? [])])]);
    },
    toggleExpanded: async (path) => {
      const { onlyChanges, changesCollapsed, expanded } = get();
      const isOpen = onlyChanges ? !changesCollapsed.includes(path) : expanded.includes(path);
      if (isOpen) get().collapse(path);
      else await get().expand(path);
    },
    expand: async (path) => {
      if (get().onlyChanges) {
        set((state) => ({ changesCollapsed: state.changesCollapsed.filter((p) => p !== path) }));
        return;
      }
      if (!get().expanded.includes(path)) set((state) => ({ expanded: [...state.expanded, path] }));
      if (!(path in get().children)) await load(path);
    },
    collapse: (path) => {
      set((state) =>
        state.onlyChanges
          ? { changesCollapsed: [...state.changesCollapsed.filter((p) => p !== path), path] }
          : { expanded: state.expanded.filter((p) => p !== path) },
      );
    },
    setShowHidden: async (showHidden) => {
      set({ showHidden });
      remember();
      await reloadLoaded();
    },
    setShowIgnored: async (showIgnored) => {
      set({ showIgnored });
      remember();
      await reloadLoaded();
    },
    setOnlyChanges: (onlyChanges) => {
      set({ onlyChanges, changesCollapsed: [] });
      remember();
    },
    select: (selected) => {
      set({ selected });
    },
    refreshPaths: async (paths) => {
      const { root, children } = get();
      if (!root) return;
      const loaded = Object.keys(children);
      if (paths.some((p) => p === root)) {
        await reloadLoaded(loaded);
        return;
      }
      const touched = new Set(paths.flatMap((p) => [p, parentOf(p)]));
      await reloadLoaded(loaded.filter((folder) => touched.has(folder)));
    },
    create: async (parent, name, kind) => {
      const created = await attempt(parent, (root) =>
        kind === "directory" ? api.createDirectory(root, parent, name) : api.createFile(root, parent, name),
      );
      if (!created) return null;
      if (parent !== get().root) await get().expand(parent);
      await load(parent);
      set({ selected: created.path });
      return created;
    },
    rename: async (path, newName) => {
      const renamed = await attempt(path, (root) => api.renameEntry(root, path, newName));
      if (!renamed) return null;
      carry(path, renamed.path);
      await load(parentOf(renamed.path));
      await reloadLoaded(get().expanded.filter((p) => isInside(renamed.path, p)));
      return renamed;
    },
    move: async (path, targetDir) => {
      if (parentOf(path) === targetDir || isInside(path, targetDir)) return null;
      const moved = await attempt(path, (root) => api.moveEntry(root, path, targetDir));
      if (!moved) return null;
      carry(path, moved.path);
      const listed = [parentOf(path), targetDir].filter((folder) => folder in get().children);
      await reloadLoaded([...listed, ...get().expanded.filter((p) => isInside(moved.path, p))]);
      return moved;
    },
    duplicate: async (path) => {
      const copy = await attempt(path, (root) => api.duplicateEntry(root, path));
      if (!copy) return null;
      await load(parentOf(copy.path));
      set({ selected: copy.path });
      return copy;
    },
    remove: async (path) => {
      const done = await attempt(path, async (root) => {
        await api.deleteEntry(root, path);
        return true;
      });
      if (!done) return false;
      set((state) => ({
        children: withoutSubtree(state.children, path),
        expanded: state.expanded.filter((p) => !isInside(path, p)),
        changesCollapsed: state.changesCollapsed.filter((p) => !isInside(path, p)),
        selected: state.selected && isInside(path, state.selected) ? null : state.selected,
      }));
      await load(parentOf(path));
      return true;
    },
    reveal: async (path) => {
      await attempt(path, (root) => api.revealInSystem(root, path));
    },
    copyPath: async (path, relative) => {
      const { root } = get();
      if (!root) return;
      try {
        await api.copyText(relative ? relativeTo(root, path) : path);
      } catch (error) {
        console.warn("cannot copy the path", error);
        set({ error: { kind: "clipboard", path } });
      }
    },
    dismissError: () => {
      set({ error: null });
    },
  };
});

