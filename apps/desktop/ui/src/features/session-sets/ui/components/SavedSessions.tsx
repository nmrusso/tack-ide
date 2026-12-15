import { useEffect } from "react";
import type { ProjectView } from "@/bindings";
import { groupSetsOf, savedSessionsOf } from "@/features/session-sets/domain/sessionSets";
import { setsOf, useSessionSetsStore } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { SavedForLaterGroup } from "./SavedForLaterGroup";
import { SavedSetsGroup } from "./SavedSetsGroup";

/**
 * What a project has saved, under its sessions in the sidebar: "Saved for later" (one session each,
 * opened by a click) and "Saved sets" (several at once, through their dialog). Two groups, so the same
 * name in both is told apart by where it is. Lists them when mounted (then `session-sets-changed`
 * keeps them current).
 */
export function SavedSessions({ project }: { project: ProjectView }) {
  const saved = useSessionSetsStore((s) => setsOf(s, project.id));

  useEffect(() => {
    void useSessionSetsStore.getState().load(project.id);
  }, [project.id]);

  return (
    <>
      <SavedForLaterGroup project={project} saved={savedSessionsOf(saved)} />
      <SavedSetsGroup project={project} sets={groupSetsOf(saved)} />
    </>
  );
}
