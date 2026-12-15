import { useEffect, useRef } from "react";
import { useArtifactsStore } from "@/features/workflows/ui/stores/artifactsStore";

/**
 * Shows and follows `root`'s artifacts (for a session's branch and name) while mounted: the store
 * watches the working tree, and unwatches on unmount (or when the place changes). Its changes arrive
 * through `useArtifactsEvents`. `sessionId` is the work context's session (`null`: none): what a
 * closed session's places showed is forgotten.
 */
export function useArtifactsWatch(
  root: string | null,
  branch: string | null = null,
  sessionName: string | null = null,
  sessionId: string | null = null,
): void {
  const holder = useRef(sessionId);
  useEffect(() => {
    holder.current = sessionId;
  });
  useEffect(() => {
    if (root === null) return;
    void useArtifactsStore.getState().open(root, { branch, sessionName }, holder.current);
    return () => {
      useArtifactsStore.getState().close();
    };
  }, [root, branch, sessionName]);
}
