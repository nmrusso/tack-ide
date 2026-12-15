import { useEffect } from "react";
import { isStorageBlocking, isStorageKnown } from "../../domain/storageState";
import { useStorageStore } from "../stores/storageStore";

/**
 * Asks the backend how this run's database startup went (once). `loaded`: the answer is in;
 * `blocking`: the startup failed and the app must show only `StorageFailedScreen`.
 */
export function useStorageStatus(): { loaded: boolean; blocking: boolean } {
  useEffect(() => {
    void useStorageStore.getState().load();
  }, []);
  const loaded = useStorageStore(isStorageKnown);
  const blocking = useStorageStore(isStorageBlocking);
  return { loaded, blocking };
}
