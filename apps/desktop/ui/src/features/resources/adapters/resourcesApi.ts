import { commands, events } from "@/bindings";
import type { ResourceDetail, ResourceUsage } from "../domain/types";

/** Samples at `detail` every `intervalMs` (the first at once), as `resource-usage-changed`. */
export async function watchResourceUsage(detail: ResourceDetail, intervalMs: number): Promise<void> {
  await commands.watchResourceUsage({ detail, intervalMs });
}

/** Stops sampling at `detail`; nobody left watching: no sampling at all. */
export async function unwatchResourceUsage(detail: ResourceDetail): Promise<void> {
  await commands.unwatchResourceUsage({ detail });
}

/** Calls `listener` with every sample taken for a watcher, in order. */
export function onResourceUsageChanged(listener: (usage: ResourceUsage) => void): Promise<() => void> {
  return events.resourceUsageChanged.listen((event) => {
    listener(event.payload.usage);
  });
}
