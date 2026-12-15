import { blockerOf, type UseBlocker } from "@/features/catalog/domain/catalogItems";
import type { CatalogItem } from "@/features/catalog/domain/types";
import { useSessionsStore } from "@/features/sessions";
import { sessionInputOf, targetOf } from "../actions/inSession";

/** Why `item` cannot be typed into the session now (live: follows the session's status); `null` when it can. */
export function useItemBlocker(item: CatalogItem, sessionId: string | null): UseBlocker | null {
  const session = useSessionsStore((s) => targetOf(s.sessions, sessionId));
  return blockerOf(item, sessionInputOf(session));
}
