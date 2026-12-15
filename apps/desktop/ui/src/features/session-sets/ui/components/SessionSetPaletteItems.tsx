import { Archive, ArchiveRestore } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useShallow } from "zustand/react/shallow";
import { useProjectsStore } from "@/features/projects";
import { CommandGroup, CommandItem } from "@/shared/ui/atoms/command-item";
import { activeSetOf, groupSetsOf } from "@/features/session-sets/domain/sessionSets";
import { useSessionSetsStore } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { useSessionsStore } from "@/features/sessions";
import { openSaveSetDialog, requestRestoreSet } from "../actions/sessionSetActions";

/**
 * The palette's "Session sets": save the shown project's open sessions as a set (or into its
 * active set), and restore any saved set of an open project.
 */
export function SessionSetPaletteItems({ choose }: { choose: (run: () => void) => void }) {
  const { t } = useTranslation();
  const projects = useProjectsStore((s) => s.projects);
  const activeProjectId = useProjectsStore((s) => s.activeProjectId);
  const byProject = useSessionSetsStore((s) => s.byProject);
  const openIds = useSessionsStore(
    useShallow((s) => s.sessions.filter((session) => session.projectId === activeProjectId).map((session) => session.id)),
  );

  const shown = projects.find((p) => p.id === activeProjectId);
  const activeSet = shown ? activeSetOf(byProject[shown.id] ?? [], new Set(openIds)) : null;
  const saved = projects.flatMap((project) => groupSetsOf(byProject[project.id] ?? []).map((set) => ({ project, set })));
  if (saved.length === 0 && (!shown || openIds.length === 0)) return null;

  return (
    <CommandGroup heading={t("sessionSets.palette.group")}>
      {shown && openIds.length > 0 && (
        <CommandItem
          value={`set-save:${shown.id}`}
          keywords={[t("sessionSets.palette.saveAs", { project: shown.name }), t("sessionSets.menu.saveAs")]}
          icon={<Archive className="size-4" />}
          onRun={() => {
            choose(() => {
              openSaveSetDialog(shown.id, "new");
            });
          }}
        >
          <span className="truncate">{t("sessionSets.palette.saveAs", { project: shown.name })}</span>
        </CommandItem>
      )}
      {shown && activeSet && (
        <CommandItem
          value={`set-update:${activeSet.id}`}
          keywords={[t("sessionSets.palette.saveCurrent", { name: activeSet.name })]}
          icon={<Archive className="size-4" />}
          onRun={() => {
            choose(() => {
              openSaveSetDialog(shown.id, "update");
            });
          }}
        >
          <span className="truncate">{t("sessionSets.palette.saveCurrent", { name: activeSet.name })}</span>
        </CommandItem>
      )}
      {saved.map(({ project, set }) => {
        const label = t("sessionSets.palette.restore", { name: set.name });
        return (
          <CommandItem
            key={set.id}
            value={`set-restore:${set.id}`}
            keywords={[label, set.name, project.name]}
            icon={<ArchiveRestore className="size-4" />}
            onRun={() => {
              choose(() => {
                requestRestoreSet(set.id);
              });
            }}
          >
            <span className="truncate">{label}</span>
            <span className="truncate text-xs text-muted-foreground">{project.name}</span>
          </CommandItem>
        );
      })}
    </CommandGroup>
  );
}
