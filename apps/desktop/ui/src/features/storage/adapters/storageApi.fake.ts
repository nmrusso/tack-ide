import { apiFake } from "@/shared/testing/mockApi";
import type { StorageStatus } from "../domain/types";
import type * as StorageApi from "./storageApi";

/** Storage opened and up to date, as on a normal start. */
export const STORAGE_READY: StorageStatus = { kind: "ready", schemaVersion: "1", migratedFrom: null, backupPath: null };

/**
 * The mock factory for `vi.mock("@/features/storage/adapters/storageApi", …)`: storage is ready. Call
 * `resetStorageApiFake()` in `beforeEach`.
 */
const fake = apiFake<typeof StorageApi>({
  getStorageStatus: () => Promise.resolve(STORAGE_READY),
});
export const mockStorageApi = fake.mock;
export const resetStorageApiFake = fake.reset;
