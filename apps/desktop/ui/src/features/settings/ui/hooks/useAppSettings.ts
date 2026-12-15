import { useEffect } from "react";
import * as api from "@/features/settings/adapters/settingsApi";
import { useAppSettingsStore } from "@/features/settings/ui/stores/appSettingsStore";
import { useSubscription } from "@/shared/hooks/useSubscription";

/**
 * Reads every setting at startup and follows `settings-changed` (another window, an import, a
 * reset): the shortcut registry and the UI language apply them at once. Mount once, at the app's root.
 */
export function useAppSettings(): void {
  useEffect(() => {
    void useAppSettingsStore.getState().load();
  }, []);
  useSubscription(() => api.onSettingsChanged(useAppSettingsStore.getState().received));
}
