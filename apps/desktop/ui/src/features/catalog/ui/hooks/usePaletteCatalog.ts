import { useEffect, useMemo, useRef } from "react";
import type { CatalogItem } from "@/features/catalog/domain/types";
import { paletteItems } from "@/features/catalog/domain/catalogItems";
import { catalogOf, useCatalogStore } from "@/features/catalog/ui/stores/catalogStore";
import type { WorkContext } from "@/features/projects";

/**
 * The skills and commands the palette lists (what can be typed as `/name `, overridden ones left out),
 * for the work context's folder (`context`, the workbench's); listed again each time the palette opens
 * (shown at once if known).
 */
export function usePaletteCatalog(context: WorkContext | null): CatalogItem[] {
  const root = context?.cwd ?? null;
  const holder = useRef(context?.sessionId ?? null);
  useEffect(() => {
    holder.current = context?.sessionId ?? null;
  });
  const items = useCatalogStore((s) => catalogOf(s, root).items);
  useEffect(() => {
    void useCatalogStore.getState().load(root, holder.current);
  }, [root]);
  return useMemo(() => paletteItems(items), [items]);
}
