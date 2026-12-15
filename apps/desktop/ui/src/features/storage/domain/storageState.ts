import type { LoadState } from "@/shared/lib/resource";
import type { StorageStatus } from "./types";

/** What the predicates read of the storage state: the backend's answer and the user's choice. */
export interface StorageView {
  /** How this run's database startup went; `null` when it could not be asked. */
  status: StorageStatus | null;
  /** The user chose to use the app after a failed startup, knowing nothing is saved. */
  continuedWithoutSaving: boolean;
}

/** The backend answered (or could not be asked): the app may show itself. */
export function isStorageKnown(state: { loadState: LoadState | undefined }): boolean {
  return state.loadState === "loaded" || state.loadState === "failed";
}

/** The startup failed and the user has not chosen to go on: the app shows the failure screen only. */
export function isStorageBlocking(state: StorageView): boolean {
  return state.status?.kind === "failed" && !state.continuedWithoutSaving;
}

/** Nothing is saved on this run (database newer than the app, or it failed to open). */
export function isSavingOff(state: StorageView): boolean {
  return state.status !== null && state.status.kind !== "ready";
}

/** Whether the database accepts changes (restoring sessions needs it). */
export function isStorageReady(state: StorageView): boolean {
  return state.status?.kind === "ready";
}
