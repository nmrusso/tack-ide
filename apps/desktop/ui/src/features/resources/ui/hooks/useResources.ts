import { useEffect } from "react";
import * as api from "@/features/resources/adapters/resourcesApi";
import { useResourcesStore } from "@/features/resources/ui/stores/resourcesStore";
import { useAppSettingsStore } from "@/features/settings";
import { useSubscription } from "@/shared/hooks/useSubscription";

/** How often the popover samples while it is open. */
export const FULL_INTERVAL_MS = 2_000;

function report(error: unknown): void {
  console.warn("resource sampling request failed", error);
}

/**
 * App-level wiring of Resources (TECHNICAL.md §3.5 Resources): routes `resource-usage-changed` to
 * the store, watches the background total at Settings → General's interval (none when it is off,
 * or before the settings are known), and the full sample while the popover is open. Each watch
 * ends with its effect, so React's StrictMode remounts leave exactly one. Mount once, at the
 * app's root.
 */
export function useResources(): void {
  useSubscription(() =>
    api.onResourceUsageChanged((usage) => {
      useResourcesStore.getState().apply(usage);
    }),
  );

  const refreshSecs = useAppSettingsStore((s) => s.settings?.general.resourceTotalRefreshSecs ?? 0);
  useEffect(() => {
    if (refreshSecs <= 0) return;
    api.watchResourceUsage("totals", refreshSecs * 1000).catch(report);
    return () => {
      api.unwatchResourceUsage("totals").catch(report);
    };
  }, [refreshSecs]);

  const isOpen = useResourcesStore((s) => s.isOpen);
  useEffect(() => {
    if (!isOpen) return;
    api.watchResourceUsage("full", FULL_INTERVAL_MS).catch(report);
    return () => {
      api.unwatchResourceUsage("full").catch(report);
    };
  }, [isOpen]);
}
