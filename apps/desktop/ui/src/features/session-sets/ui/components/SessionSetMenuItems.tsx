import { useTranslation } from "react-i18next";
import { useShallow } from "zustand/react/shallow";
import type { ProjectView } from "@/bindings";
import { activeSetOf } from "@/features/session-sets/domain/sessionSets";
import { setsOf, useSessionSetsStore } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { useSessionsStore } from "@/features/sessions";
import { ContextMenuItem, ContextMenuSeparator } from "@/shared/ui/atoms/context-menu";
import { openSaveSetDialog } from "../actions/sessionSetActions";

/**
 * The session-set items of a project's right-click menu, while it has open sessions: "Save sessions
 * as…" and, while one of its sets is open (restored, or saved and kept open), "Save current set".
 */
export function SessionSetMenuItems({ project }: { project: ProjectView }) {
  const { t } = useTranslation();
  const openIds = useSessionsStore(
    useShallow((s) => s.sessions.filter((session) => session.projectId === project.id).map((session) => session.id)),
  );
  const sets = useSessionSetsStore((s) => setsOf(s, project.id));
  if (openIds.length === 0) return null;
  const activeSet = activeSetOf(sets, new Set(openIds));

  return (
    <>
      <ContextMenuSeparator />
      <ContextMenuItem
        onSelect={() => {
          openSaveSetDialog(project.id, "new");
        }}
      >
        {t("sessionSets.menu.saveAs")}
      </ContextMenuItem>
      {activeSet && (
        <ContextMenuItem
          onSelect={() => {
            openSaveSetDialog(project.id, "update");
          }}
        >
          {t("sessionSets.menu.saveCurrent", { name: activeSet.name })}
        </ContextMenuItem>
      )}
    </>
  );
}
