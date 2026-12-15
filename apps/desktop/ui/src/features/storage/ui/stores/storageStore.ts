import { create } from "zustand";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";
import * as api from "@/features/storage/adapters/storageApi";
import type { StorageView } from "../../domain/storageState";
import type { StorageStatus } from "../../domain/types";

interface StorageState extends StorageView {
  /** Where asking the backend stands (the app waits for an answer before showing anything). */
  loadState: LoadState | undefined;
  /** Asks the backend once per run (the outcome never changes while the app runs). */
  load: () => Promise<void>;
  continueWithoutSaving: () => void;
}

/** The one thing read: this run's storage status. */
const STATUS = "status";

export const useStorageStore = create<StorageState>()((set, get) => {
  const loader = createKeyedLoader<typeof STATUS, StorageStatus>({
    key: () => STATUS,
    fetch: () => api.getStorageStatus(),
    stateOf: () => get().loadState,
    onStart: () => {
      set({ loadState: "loading" });
    },
    onLoad: (_, status) => {
      set({ status, loadState: "loaded" });
    },
    onFail: (_, error) => {
      // Without an answer the app runs as usual: saves report their own errors.
      console.warn("cannot read the storage status", error);
      set({ loadState: "failed" });
    },
  });
  return {
    loadState: undefined,
    status: null,
    continuedWithoutSaving: false,
    load: () => loader.ensure(STATUS),
    continueWithoutSaving: () => {
      set({ continuedWithoutSaving: true });
    },
  };
});
