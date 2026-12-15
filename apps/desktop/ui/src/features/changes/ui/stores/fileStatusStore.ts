import { create } from "zustand";
import type { ChangesUpdatedEvent, WorktreeFileStatusView } from "@/bindings";
import * as api from "@/features/changes/adapters/changesApi";
import { NO_DECORATIONS, type GitDecorations } from "@/features/files";
import { decorationsOf } from "../../domain/fileStatusDecorations";
import { isInside } from "@/shared/lib/paths";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";

/** How long announcements for one folder are gathered before its status is read again. */
export const REFRESH_DELAY_MS = 150;

export interface DirectoryStatus {
  /** The last status read; `null` outside git or when it could not be read. */
  view: WorktreeFileStatusView | null;
  decorations: GitDecorations;
  /** Counts the reads that answered: whatever derives from the status (the gutter) reads again on it. */
  generation: number;
}

interface FileStatusState {
  /** By the folder asked about (a file tree's root, an editor's root). */
  byDirectory: Readonly<Record<string, DirectoryStatus>>;
  /** Where reading each folder's status stands; absent until asked. */
  loadStates: Readonly<Record<string, LoadState>>;
  /** Reads the git status of the worktree `directory` is in (again: an older read's answer is dropped). */
  load: (directory: string) => Promise<void>;
  /** The backend says a worktree's changes may be different: read the folders in it again (debounced). */
  handleChangesUpdated: (event: ChangesUpdatedEvent) => void;
}

export const useFileStatusStore = create<FileStatusState>()((set, get) => {
  /** The pending re-read of each folder. One left from before a reset reads nothing (no state). */
  const timers = new Map<string, ReturnType<typeof setTimeout>>();

  /** What a folder's status is now: `view` (`null` outside git or unreadable). */
  const record = (directory: string, view: WorktreeFileStatusView | null) => {
    set((state) => {
      const previous = state.byDirectory[directory];
      return {
        byDirectory: {
          ...state.byDirectory,
          [directory]: {
            view,
            decorations: view ? decorationsOf(view) : NO_DECORATIONS,
            generation: (previous?.generation ?? 0) + 1,
          },
        },
        loadStates: { ...state.loadStates, [directory]: view ? "loaded" : "failed" },
      };
    });
  };

  const loader = createKeyedLoader<string, WorktreeFileStatusView>({
    key: (directory) => directory,
    fetch: (directory) => api.worktreeFileStatus(directory),
    stateOf: (directory) => get().loadStates[directory],
    onStart: (directory) => {
      set((state) => ({ loadStates: { ...state.loadStates, [directory]: "loading" } }));
    },
    onLoad: record,
    onFail: (directory, error) => {
      // Outside git, or git failed: the tree simply shows no colors.
      if (!api.isChangesCommandError(error)) console.warn("cannot read the file status", error);
      record(directory, null);
    },
  });

  return {
    byDirectory: {},
    loadStates: {},
    load: loader.load,
    handleChangesUpdated: ({ root }) => {
      for (const [directory, status] of Object.entries(get().byDirectory)) {
        const about = status.view ? status.view.root === root : isInside(root, directory);
        if (!about) continue;
        clearTimeout(timers.get(directory));
        timers.set(
          directory,
          setTimeout(() => {
            timers.delete(directory);
            void loader.refresh(directory);
          }, REFRESH_DELAY_MS),
        );
      }
    },
  };
});
