import { describe, expect, it, vi } from "vitest";
import { resetStores } from "@/shared/testing/resetStores";
import * as api from "@/features/storage/adapters/storageApi";
import { isSavingOff, isStorageBlocking, isStorageKnown } from "../../domain/storageState";
import type { StorageStatus } from "../../domain/types";
import { useStorageStore } from "./storageStore";

vi.mock("@/features/storage/adapters/storageApi");

const ready: StorageStatus = { kind: "ready", schemaVersion: "20261201000000", migratedFrom: null, backupPath: null };
const newer: StorageStatus = {
  kind: "newerThanApp",
  databaseVersion: "20270101000000",
  appVersion: "20261201000000",
  databasePath: "/home/u/.local/share/tack-ide/state.db",
};
const failed: StorageStatus = {
  kind: "failed",
  error: "migration 20261201000000 failed",
  restoredBackupPath: null,
  databasePath: null,
  logDir: "/home/u/.local/share/tack-ide/logs",
};

describe("storageStore", () => {
  it("is unknown until the backend answers", () => {
    expect(isStorageKnown(useStorageStore.getState())).toBe(false);
  });

  it("asks the backend once, even when loaded twice", async () => {
    vi.mocked(api.getStorageStatus).mockResolvedValue(ready);

    await Promise.all([useStorageStore.getState().load(), useStorageStore.getState().load()]);

    expect(api.getStorageStatus).toHaveBeenCalledTimes(1);
    expect(useStorageStore.getState().status).toEqual(ready);
    expect(isSavingOff(useStorageStore.getState())).toBe(false);
    expect(isStorageBlocking(useStorageStore.getState())).toBe(false);
  });

  it("a newer database: the app runs, saving is off", async () => {
    vi.mocked(api.getStorageStatus).mockResolvedValue(newer);

    await useStorageStore.getState().load();

    expect(isStorageBlocking(useStorageStore.getState())).toBe(false);
    expect(isSavingOff(useStorageStore.getState())).toBe(true);
  });

  it("a failed startup blocks until the user continues without saving", async () => {
    vi.mocked(api.getStorageStatus).mockResolvedValue(failed);

    await useStorageStore.getState().load();
    expect(isStorageBlocking(useStorageStore.getState())).toBe(true);

    useStorageStore.getState().continueWithoutSaving();

    expect(isStorageBlocking(useStorageStore.getState())).toBe(false);
    expect(isSavingOff(useStorageStore.getState())).toBe(true);
  });

  it("does not block the app when the status cannot be asked", async () => {
    vi.mocked(api.getStorageStatus).mockRejectedValue(new Error("bridge down"));
    vi.spyOn(console, "warn").mockImplementation(() => undefined);

    await useStorageStore.getState().load();

    expect(isStorageKnown(useStorageStore.getState())).toBe(true);
    expect(isStorageBlocking(useStorageStore.getState())).toBe(false);
    expect(isSavingOff(useStorageStore.getState())).toBe(false);
  });

  it("asks again after resetStores(), and drops the answer of a read from before it", async () => {
    let answer!: (status: StorageStatus) => void;
    vi.mocked(api.getStorageStatus).mockReturnValueOnce(
      new Promise((resolve) => {
        answer = resolve;
      }),
    );
    const before = useStorageStore.getState().load();

    resetStores();
    answer(failed);
    await before;

    expect(isStorageKnown(useStorageStore.getState())).toBe(false);
    vi.mocked(api.getStorageStatus).mockResolvedValueOnce(ready);
    await useStorageStore.getState().load();
    expect(useStorageStore.getState().status).toEqual(ready);
    expect(api.getStorageStatus).toHaveBeenCalledTimes(2);
  });
});
