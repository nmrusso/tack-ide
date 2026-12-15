import { useEffect, useRef } from "react";
import { onCatalogChanged } from "@/features/catalog/adapters/catalogApi";
import { useCatalogStore } from "@/features/catalog/ui/stores/catalogStore";
import { useSubscription } from "@/shared/hooks/useSubscription";

/**
 * Shows and follows `root`'s catalog (`null`: the user's only) while mounted: lists it, watches its
 * folders and the user's, refetches on `catalog-changed`, and stops following `root` on unmount or
 * when it changes (the open item closes then). `sessionId` is the work context's session (`null`:
 * none): a root only closed sessions used is forgotten.
 */
export function useCatalogWatch(root: string | null, sessionId: string | null = null): void {
  const holder = useRef(sessionId);
  useEffect(() => {
    holder.current = sessionId;
  });
  useSubscription(() =>
    onCatalogChanged((change) => {
      useCatalogStore.getState().handleChanged(change);
    }),
  );
  useEffect(() => {
    void useCatalogStore.getState().follow(root, holder.current);
    return () => {
      useCatalogStore.getState().unfollow(root);
      useCatalogStore.getState().hideItem();
    };
  }, [root]);
}
