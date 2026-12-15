import { commands } from "@/bindings";
import type { StorageStatus } from "../domain/types";

/** The outcome of this run's database startup. The backend decides it before the UI exists. */
export function getStorageStatus(): Promise<StorageStatus> {
  return commands.getStorageStatus();
}
