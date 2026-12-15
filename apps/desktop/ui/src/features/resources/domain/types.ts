import type {
  ResourceDetailView,
  ResourceRowView_Serialize,
  ResourceTotalsView_Serialize,
  ResourceUsageView_Serialize,
} from "@/bindings";

/**
 * One sample of what the app's processes use. CPU is a share of the whole machine (0–100: 100 =
 * all `cpuCount` cores busy), `null` until there is an earlier sample to compare with;
 * memory is in bytes (PSS, RSS where PSS cannot be read).
 */
export type ResourceUsage = ResourceUsageView_Serialize;
/** What one session, terminal or the app itself uses, with its busiest processes. */
export type ResourceRow = ResourceRowView_Serialize;
/** What every process of the app uses, together. */
export type ResourceTotals = ResourceTotalsView_Serialize;
/** `totals`: the button's background total; `full`: the popover's rows. */
export type ResourceDetail = ResourceDetailView;
