import { create } from "zustand";
import type { FileContentView } from "@/bindings";
import * as api from "@/features/files/adapters/filesApi";
import type { FilesError } from "../../domain/types";
import { fromDisk, isDirty, type OpenFile, type TextContent } from "../../domain/openFile";
import { baseName, isInside, renamedPath } from "@/shared/lib/paths";
import { toUiError } from "@/shared/adapters/commandError";

interface EditorState {
  files: OpenFile[];
  /** The file last opened or activated: the one the layout shows (in its pane). */
  activePath: string | null;
  /** Bumped on every open or activation, so the layout shows `activePath` even if it already was. */
  openRequest: number;
  /** A file with unsaved changes asked to close: the discard dialog asks first. */
  closeRequest: string | null;
  /** The open file whose view should take the keyboard focus as soon as it shows (then cleared). */
  pendingFocus: string | null;
  open: (root: string, path: string, options?: { focus?: boolean }) => Promise<void>;
  activate: (path: string) => void;
  /** The view of `path` took the focus it was asked for. */
  focusTaken: (path: string) => void;
  close: (path: string) => void;
  /** Closes a file, asking first (`closeRequest`) when it has unsaved changes. */
  requestClose: (path: string) => void;
  /** The discard dialog was dismissed: the file stays open. */
  cancelClose: () => void;
  edit: (path: string, buffer: string) => void;
  /** Saves over the version read; on a conflict keeps both versions for the banner. */
  save: (path: string) => Promise<boolean>;
  /** Replaces the buffer with the disk's content. */
  reload: (path: string) => Promise<void>;
  /** Saves the buffer over whatever the disk has (the banner's Overwrite). */
  overwrite: (path: string) => Promise<void>;
  /** A batch of changes under `root` (the watcher): reloads clean files, flags conflicts in dirty ones. */
  externalChange: (root: string, paths: readonly string[]) => Promise<void>;
  /** An entry was renamed or moved from `from` to `to` (in the tree): open files under it follow. */
  pathMoved: (from: string, to: string) => void;
  /**
   * The folder files were opened from moved (the session went into a worktree): every file opened
   * under `from` reopens at the same relative path under `to`, read again from there. A file with
   * unsaved changes stays where it is, so nothing is lost; resolves to those files.
   */
  remapRoot: (from: string, to: string) => Promise<OpenFile[]>;
  toggleMarkdownSource: (path: string) => void;
  toggleDiff: (path: string) => void;
}

const INITIAL = {
  files: [],
  activePath: null,
  openRequest: 0,
  closeRequest: null,
  pendingFocus: null,
} satisfies Partial<EditorState>;

function toError(error: unknown, path: string): FilesError {
  return { kind: toUiError(api.isFilesCommandError, error, "files: the editor action").kind, path };
}

const isKind = (error: unknown, kind: FilesError["kind"]) =>
  api.isFilesCommandError(error) && error.kind === kind;

export const useEditorStore = create<EditorState>()((set, get) => {
  const find = (path: string) => get().files.find((f) => f.path === path);

  const update = (path: string, change: (file: OpenFile) => Partial<OpenFile>) => {
    set((state) => ({
      files: state.files.map((f) => (f.path === path ? { ...f, ...change(f) } : f)),
    }));
  };

  const updateText = (path: string, change: (content: TextContent) => Partial<TextContent>) => {
    update(path, (f) => (f.content.kind === "text" ? { content: { ...f.content, ...change(f.content) } } : {}));
  };

  const replaceFromDisk = (path: string, view: FileContentView) => {
    update(path, (f) => ({ content: fromDisk(view), revision: f.revision + 1 }));
  };

  /** Re-reads one open file after an external change. */
  const recheck = async (file: OpenFile) => {
    if (file.content.kind === "loading" || file.content.kind === "error") return;
    let view: FileContentView;
    try {
      view = await api.readFile(file.root, file.path);
    } catch (error) {
      if (isKind(error, "notFound")) updateText(file.path, () => ({ deleted: true }));
      else console.warn("cannot re-read an open file", error);
      return;
    }
    const current = find(file.path);
    if (!current) return;
    const content = current.content;
    if (content.kind !== "text") {
      replaceFromDisk(file.path, view);
      return;
    }
    if (view.kind === "text" && view.version.hash === content.version.hash) {
      updateText(file.path, () => ({ deleted: false }));
      return;
    }
    if (!isDirty(current)) {
      replaceFromDisk(file.path, view);
      return;
    }
    if (view.kind === "text") {
      updateText(file.path, () => ({ conflict: { disk: view.content, version: view.version }, deleted: false }));
    }
  };

  const write = async (path: string, overwrite: boolean): Promise<boolean> => {
    const file = find(path);
    if (file?.content.kind !== "text" || file.content.saving) return false;
    const { buffer } = file.content;
    const expectedHash = overwrite
      ? (file.content.conflict?.version.hash ?? file.content.version.hash)
      : file.content.version.hash;
    updateText(path, () => ({ saving: true, saveError: null }));
    try {
      const version = await api.writeFile(file.root, path, buffer, expectedHash, overwrite);
      updateText(path, () => ({ saved: buffer, version, conflict: null, deleted: false, saving: false }));
      update(path, () => ({ showDiff: false }));
      return true;
    } catch (error) {
      updateText(path, () => ({ saving: false }));
      if (!isKind(error, "fileChangedSinceRead")) {
        updateText(path, () => ({ saveError: toError(error, path) }));
        return false;
      }
      try {
        const disk = await api.readFile(file.root, path);
        if (disk.kind === "text") {
          updateText(path, () => ({ conflict: { disk: disk.content, version: disk.version } }));
        }
      } catch (readError) {
        updateText(path, () => ({ saveError: toError(readError, path) }));
      }
      return false;
    }
  };

  return {
    ...INITIAL,
    open: async (root, path, options) => {
      const pendingFocus = (state: EditorState) => (options?.focus ? path : state.pendingFocus);
      if (find(path)) {
        set((state) => ({ activePath: path, pendingFocus: pendingFocus(state), openRequest: state.openRequest + 1 }));
        return;
      }
      const file: OpenFile = {
        root,
        path,
        name: baseName(path),
        content: { kind: "loading" },
        revision: 0,
        markdownSource: false,
        showDiff: false,
      };
      set((state) => ({
        files: [...state.files, file],
        activePath: path,
        pendingFocus: pendingFocus(state),
        openRequest: state.openRequest + 1,
      }));
      try {
        const view = await api.readFile(root, path);
        if (find(path)) update(path, () => ({ content: fromDisk(view) }));
      } catch (error) {
        if (find(path)) update(path, () => ({ content: { kind: "error", error: toError(error, path) } }));
      }
    },
    activate: (path) => {
      set((state) => ({ activePath: path, pendingFocus: path, openRequest: state.openRequest + 1 }));
    },
    focusTaken: (path) => {
      if (get().pendingFocus === path) set({ pendingFocus: null });
    },
    close: (path) => {
      set((state) => {
        const index = state.files.findIndex((f) => f.path === path);
        const files = state.files.filter((f) => f.path !== path);
        const neighbour = files[index] ?? files[index - 1];
        return {
          files,
          activePath: state.activePath === path ? (neighbour?.path ?? null) : state.activePath,
          closeRequest: state.closeRequest === path ? null : state.closeRequest,
          pendingFocus: state.pendingFocus === path ? null : state.pendingFocus,
        };
      });
    },
    requestClose: (path) => {
      const file = find(path);
      if (!file) return;
      if (isDirty(file)) set({ closeRequest: path });
      else get().close(path);
    },
    cancelClose: () => {
      set({ closeRequest: null });
    },
    edit: (path, buffer) => {
      updateText(path, () => ({ buffer }));
    },
    save: async (path) => {
      const file = find(path);
      if (!file || (!isDirty(file) && file.content.kind === "text" && !file.content.deleted)) return false;
      return write(path, false);
    },
    reload: async (path) => {
      const file = find(path);
      if (!file) return;
      try {
        replaceFromDisk(path, await api.readFile(file.root, path));
        update(path, () => ({ showDiff: false }));
      } catch (error) {
        updateText(path, () => ({ saveError: toError(error, path) }));
      }
    },
    overwrite: async (path) => {
      await write(path, true);
    },
    externalChange: async (root, paths) => {
      const all = paths.includes(root);
      const changed = new Set(paths);
      const affected = get().files.filter(
        (f) => isInside(root, f.path) && (all || changed.has(f.path)),
      );
      await Promise.all(affected.map(recheck));
    },
    pathMoved: (from, to) => {
      set((state) => ({
        files: state.files.map((f) => {
          const path = renamedPath(f.path, from, to);
          return path ? { ...f, path, name: baseName(path) } : f;
        }),
        activePath: state.activePath ? (renamedPath(state.activePath, from, to) ?? state.activePath) : null,
        closeRequest: state.closeRequest ? (renamedPath(state.closeRequest, from, to) ?? state.closeRequest) : null,
      }));
    },
    remapRoot: async (from, to) => {
      if (from === to) return [];
      const kept: OpenFile[] = [];
      const moved = new Map<string, string>();
      for (const file of get().files) {
        if (file.root !== from || !isInside(from, file.path)) continue;
        if (isDirty(file)) {
          kept.push(file);
          continue;
        }
        const path = to + file.path.slice(from.replace(/\/$/, "").length);
        // Already open there: this one stays rather than showing the same file twice.
        if (!find(path)) moved.set(file.path, path);
      }
      if (moved.size === 0) return kept;
      const follow = (path: string | null) => (path === null ? null : (moved.get(path) ?? path));
      set((state) => ({
        files: state.files.map((f) => {
          const path = moved.get(f.path);
          return path
            ? { ...f, root: to, path, name: baseName(path), content: { kind: "loading" }, revision: f.revision + 1, showDiff: false }
            : f;
        }),
        activePath: follow(state.activePath),
        closeRequest: follow(state.closeRequest),
        pendingFocus: follow(state.pendingFocus),
      }));
      await Promise.all(
        [...moved.values()].map(async (path) => {
          try {
            const view = await api.readFile(to, path);
            if (find(path)) update(path, () => ({ content: fromDisk(view) }));
          } catch (error) {
            if (find(path)) update(path, () => ({ content: { kind: "error", error: toError(error, path) } }));
          }
        }),
      );
      return kept;
    },
    toggleMarkdownSource: (path) => {
      update(path, (f) => ({ markdownSource: !f.markdownSource }));
    },
    toggleDiff: (path) => {
      update(path, (f) => ({ showDiff: !f.showDiff }));
    },
  };
});

/**
 * Public API: opens a file (or activates it if it is open). The layout shows it in a pane; `focus`
 * moves the keyboard to it.
 */
export function openFile(root: string, path: string, options?: { focus?: boolean }): Promise<void> {
  return useEditorStore.getState().open(root, path, options);
}

/** Public API: the open files (follows them while mounted). */
export function useOpenFiles(): OpenFile[] {
  return useEditorStore((s) => s.files);
}

/** Public API: the path of the file shown last, or `null` when none is open (follows it while mounted). */
export function useActiveFilePath(): string | null {
  return useEditorStore((s) => s.activePath);
}

/**
 * Public API: the folder files were opened from moved to `to` (the session went into a worktree);
 * clean files follow to the same relative path, unsaved ones stay. Resolves to the ones that stayed.
 */
export function remapOpenFiles(from: string, to: string): Promise<OpenFile[]> {
  return useEditorStore.getState().remapRoot(from, to);
}
