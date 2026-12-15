import { commands, events, type CatalogCommandError } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { CatalogChange, CatalogDocument, CatalogItem } from "../domain/types";

/** Whether a rejection is the backend's `CatalogCommandError` (`{ kind, message }`). */
export const isCatalogCommandError = isCommandError<CatalogCommandError["kind"]>({
  invalidInput: true,
  unknownRoot: true,
  notListed: true,
  notFound: true,
  tooLarge: true,
  io: true,
  watch: true,
  internal: true,
});

/**
 * Every skill, command, agent and prompt available to a session working in `root` (`null`: only the
 * user's, the enabled plugins' and Codex's), in display order, overridden ones marked.
 */
export function listCatalog(root: string | null): Promise<CatalogItem[]> {
  return commands.listCatalog({ root });
}

/** A listed item's file (only paths a listing returned). */
export function readCatalogItem(path: string): Promise<CatalogDocument> {
  return commands.readCatalogItem({ path });
}

/** Follows the user's catalog folders and `root`'s own; changes arrive through `onCatalogChanged`. */
export async function watchCatalog(root: string | null): Promise<void> {
  await commands.watchCatalog({ root });
}

/** Stops following `root`'s own catalog folders (the user's keep being followed). */
export async function unwatchCatalog(root: string): Promise<void> {
  await commands.unwatchCatalog({ root });
}

/** Calls `listener` whenever a followed catalog changes. Resolves to the unsubscribe function. */
export function onCatalogChanged(listener: (change: CatalogChange) => void): Promise<() => void> {
  return events.catalogChangedEvent.listen((event) => {
    listener(event.payload);
  });
}
