import { useEffect } from "react";
import { useSubscription } from "@/shared/hooks/useSubscription";
import { onUpdateAvailable } from "@/features/updates/adapters/updatesApi";
import { useUpdateStore } from "@/features/updates/ui/stores/updateStore";

/**
 * Offers the newer release the backend finds while mounted: follows `update-available` and checks
 * once (the startup event may fire before this listens). Mount once, at the app's root.
 */
export function useUpdatesEvents(): void {
  useSubscription(() =>
    onUpdateAvailable((found) => {
      useUpdateStore.getState().offer(found);
    }),
  );
  useEffect(() => {
    void useUpdateStore.getState().check();
  }, []);
}
