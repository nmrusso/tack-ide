import { useState } from "react";
import { loadUnfolded, saveUnfolded } from "@/features/session-sets/adapters/savedGroupsStorage";
import type { SavedGroup } from "@/features/session-sets/domain/types";

/** Whether a project's saved group is unfolded, and its toggle; remembered across restarts. */
export function useGroupFold(projectId: string, group: SavedGroup): { unfolded: boolean; toggle: () => void } {
  const [unfolded, setUnfolded] = useState(() => loadUnfolded(projectId, group));
  return {
    unfolded,
    toggle: () => {
      setUnfolded(!unfolded);
      saveUnfolded(projectId, group, !unfolded);
    },
  };
}
