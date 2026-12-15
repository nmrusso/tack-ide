import { onChangesUpdated } from "@/features/changes/adapters/changesApi";
import { reloadAfterTrustChange } from "@/features/changes/ui/actions/trustChanges";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { useFileStatusStore } from "@/features/changes/ui/stores/fileStatusStore";
import { usePushedChangesStore } from "@/features/changes/ui/stores/pushedChangesStore";
import { onProjectTrustChanged } from "@/features/projects";
import { useSharedSubscription } from "@/shared/hooks/useSubscription";
import { sharedSubscription } from "@/shared/lib/subscription";

/** One backend subscription shared by every mounted view of the changes (the tab, the diff, the tree, the editor). */
const changesUpdated = sharedSubscription(
  () =>
    onChangesUpdated((event) => {
      useChangesStore.getState().handleChangesUpdated(event);
      useFileStatusStore.getState().handleChangesUpdated(event);
      usePushedChangesStore.getState().handleChangesUpdated(event);
    }),
  "changes-updated",
);

/** The same for `project-trust-changed`: git reads an untrusted folder differently. */
const trustChanged = sharedSubscription(
  () => onProjectTrustChanged((change) => void reloadAfterTrustChange(change)),
  "project-trust-changed",
);

/**
 * Routes `changes-updated` and `project-trust-changed` to the changes, pushed changes and file status stores while
 * mounted: whatever shows those changes (the tab, the diff, the tree's colors, the editor gutter)
 * reloads.
 */
export function useChangesEvents(): void {
  useSharedSubscription(changesUpdated);
  useSharedSubscription(trustChanged);
}
