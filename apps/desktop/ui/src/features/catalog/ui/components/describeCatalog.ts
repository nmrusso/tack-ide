import type { TFunction } from "i18next";
import type { ShadowingView } from "@/bindings";
import type { CatalogItem, CatalogSource } from "@/features/catalog/domain/types";
import type { UseBlocker } from "@/features/catalog/domain/catalogItems";

/** A group's heading: "Project", "User", "Plugin slack", "Codex". */
export function sourceLabel(t: TFunction, source: CatalogSource): string {
  return source.kind === "plugin" ? t("catalog.source.plugin", { name: source.name }) : t(`catalog.source.${source.kind}`);
}

/** "Overridden by user skill": which definition Claude Code uses instead. */
export function shadowedText(t: TFunction, shadowing: ShadowingView): string {
  const source =
    shadowing.source.kind === "plugin"
      ? t("catalog.sourceWord.plugin", { name: shadowing.source.name })
      : t(`catalog.sourceWord.${shadowing.source.kind}`);
  return t("catalog.shadowed", { source, kind: t(`catalog.kindWord.${shadowing.kind}`) });
}

/** What "Use in session" types: the item's invocation (`/review `), or for an agent a prompt to finish. */
export function textToType(t: TFunction, item: CatalogItem): string | null {
  if (item.invocation != null) return item.invocation;
  return item.kind === "agent" ? t("catalog.use.agentTemplate", { name: item.qualifiedName }) : null;
}

/** Why an item cannot be used in the session, in the user's language. */
export function blockerText(t: TFunction, blocker: UseBlocker): string {
  if (blocker.reason === "otherProvider") {
    // Two CLIs: the session runs the other one.
    const current = blocker.provider === "claude" ? "codex" : "claude";
    return t("catalog.use.blocked.otherProvider", {
      provider: t(`providers.names.${blocker.provider}`),
      current: t(`providers.names.${current}`),
    });
  }
  return t(`catalog.use.blocked.${blocker.reason}`);
}
