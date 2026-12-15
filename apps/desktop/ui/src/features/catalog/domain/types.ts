import type {
  CatalogChangedEvent_Serialize,
  CatalogDocumentView,
  CatalogItemKindView,
  CatalogItemView_Serialize,
  CatalogSourceView,
} from "@/bindings";

/** A skill, command, agent, Codex prompt or `AGENTS.md`, as the catalog lists it. */
export type CatalogItem = CatalogItemView_Serialize;
export type CatalogItemKind = CatalogItemKindView;
export type CatalogSource = CatalogSourceView;
/** A listed item's file: its frontmatter and its Markdown body. */
export type CatalogDocument = CatalogDocumentView;
/** `root` `null`: the user's, a plugin's or Codex's definitions changed (every catalog). */
export type CatalogChange = CatalogChangedEvent_Serialize;
