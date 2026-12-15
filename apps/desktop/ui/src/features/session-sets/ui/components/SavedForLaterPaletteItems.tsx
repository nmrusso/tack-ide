import { Bookmark } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useProjectsStore } from "@/features/projects";
import { ProviderIcon } from "@/features/providers";
import { savedSessionOf, savedSessionsOf } from "@/features/session-sets/domain/sessionSets";
import { useSessionSetsStore } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { sessionLabel, useSessionsStore } from "@/features/sessions";
import { CommandGroup, CommandItem } from "@/shared/ui/atoms/command-item";
import { openSavedSession, requestSaveForLater } from "../actions/savedSessionActions";

/** The palette's "Saved for later": save the active session, and open each one saved in an open project. */
export function SavedForLaterPaletteItems({ choose }: { choose: (run: () => void) => void }) {
  const { t } = useTranslation();
  const projects = useProjectsStore((s) => s.projects);
  const byProject = useSessionSetsStore((s) => s.byProject);
  const active = useSessionsStore((s) => s.sessions.find((session) => session.id === s.activeId));
  const saved = projects.flatMap((project) => savedSessionsOf(byProject[project.id] ?? []).map((set) => ({ project, set })));
  if (!active && saved.length === 0) return null;
  const saveLabel = active ? t("sessionSets.later.palette.save", { name: sessionLabel(t, active) }) : "";

  return (
    <CommandGroup heading={t("sessionSets.later.title")}>
      {active && (
        <CommandItem
          value={`save-for-later:${active.id}`}
          keywords={[saveLabel, t("sessionSets.later.save")]}
          icon={<Bookmark className="size-4" />}
          onRun={() => {
            choose(() => {
              requestSaveForLater(active.id);
            });
          }}
        >
          <span className="truncate">{saveLabel}</span>
        </CommandItem>
      )}
      {saved.map(({ project, set }) => {
        const label = t("sessionSets.later.palette.open", { name: set.name });
        return (
          <CommandItem
            key={set.id}
            value={`open-saved:${set.id}`}
            keywords={[label, set.name, project.name]}
            icon={<ProviderIcon provider={savedSessionOf(set)?.provider ?? "claude"} />}
            onRun={() => {
              choose(() => {
                void openSavedSession(set.id);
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
