import type { ProviderKindView } from "@/bindings";
import type { InputBlocker } from "@/features/sessions";
import type { CatalogItem, CatalogSource } from "./types";

/** A source as a stable key: `project`, `user`, `plugin:<name>` or `codex`. */
function sourceKey(source: CatalogSource): string {
  return source.kind === "plugin" ? `plugin:${source.name}` : source.kind;
}

export interface CatalogGroup {
  key: string;
  source: CatalogSource;
  items: CatalogItem[];
}

/** The items grouped by source, groups and items in the backend's display order. */
export function groupBySource(items: readonly CatalogItem[]): CatalogGroup[] {
  const groups = new Map<string, CatalogGroup>();
  for (const item of items) {
    const key = sourceKey(item.source);
    const group = groups.get(key);
    if (group) group.items.push(item);
    else groups.set(key, { key, source: item.source, items: [item] });
  }
  return [...groups.values()];
}

/** The items whose name, qualified name or description contains `query` (any case); all for a blank one. */
export function filterCatalog(items: readonly CatalogItem[], query: string): CatalogItem[] {
  const needle = query.trim().toLocaleLowerCase();
  if (!needle) return [...items];
  return items.filter((item) =>
    [item.name, item.qualifiedName, item.description].some((text) => text.toLocaleLowerCase().includes(needle)),
  );
}

/** What the palette lists: the items typed as a command (`/name `), not the overridden definitions. */
export function paletteItems(items: readonly CatalogItem[]): CatalogItem[] {
  return items.filter((item) => item.invocation != null && item.shadowedBy == null);
}

/** The CLI an item is for: Codex's prompts, skills and `AGENTS.md`, else Claude Code's. */
function providerOf(item: CatalogItem): ProviderKindView {
  return item.source.kind === "codex" ? "codex" : "claude";
}

/**
 * Why "Use in session" cannot type an item: no session, nothing to type (an `AGENTS.md`, a skill
 * only the agent uses), the session runs the other CLI, or its CLI cannot take text now.
 */
export type UseBlocker =
  | { reason: "noSession" }
  | { reason: "notInvocable" }
  | { reason: "instructions" }
  | { reason: "otherProvider"; provider: ProviderKindView }
  | { reason: InputBlocker };

/** A session as "Use in session" sees it: the CLI it runs, and why that CLI cannot take text now (`null`: it can). */
export interface SessionInput {
  provider: ProviderKindView;
  blocker: InputBlocker | null;
}

/** {@link UseBlocker} of typing `item` into `session`; `null` when it can be typed. */
export function blockerOf(item: CatalogItem, session: SessionInput | null): UseBlocker | null {
  if (item.kind === "instructions") return { reason: "instructions" };
  if (item.invocation == null && item.kind !== "agent") return { reason: "notInvocable" };
  if (session === null) return { reason: "noSession" };
  const provider = providerOf(item);
  if (provider !== session.provider) return { reason: "otherProvider", provider };
  return session.blocker === null ? null : { reason: session.blocker };
}
