import { Folder } from "lucide-react";
import { useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { RecentProjectView } from "@/bindings";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { formatDateTime, formatRelativeTime } from "@/shared/lib/relativeTime";

function RecentProjectItem({ project, now }: { project: RecentProjectView; now: number }) {
  const { t, i18n } = useTranslation();
  const nameId = useId();
  const detailsId = useId();
  const opening = useProjectsStore((s) => s.opening);
  const openPath = useProjectsStore((s) => s.openPath);

  return (
    <li>
      <button
        type="button"
        aria-labelledby={nameId}
        aria-describedby={detailsId}
        disabled={opening}
        title={project.root}
        className="flex w-full items-start gap-2 rounded-md px-2 py-1.5 text-left hover:bg-accent focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none disabled:opacity-50"
        onClick={() => {
          void openPath(project.root);
        }}
      >
        <Folder aria-hidden className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
        <span className="flex min-w-0 flex-1 flex-col">
          <span className="flex items-center gap-2">
            <span id={nameId} className="truncate text-sm font-medium">
              {project.name}
            </span>
          </span>
          <span id={detailsId} className="flex flex-col text-xs text-muted-foreground">
            {project.isOpen && (
              <span className="w-fit rounded-sm bg-secondary px-1 text-secondary-foreground">
                {t("projects.recent.open")}
              </span>
            )}{" "}
            <span className="truncate font-mono">{project.root}</span>{" "}
            <time
              dateTime={new Date(project.lastOpenedAt).toISOString()}
              title={formatDateTime(project.lastOpenedAt, i18n.language)}
            >
              {t("projects.recent.lastOpened", {
                when: formatRelativeTime(project.lastOpenedAt, now, i18n.language),
              })}
            </time>
          </span>
        </span>
      </button>
    </li>
  );
}

/**
 * The recently opened projects (read when shown); clicking one reopens it without the picker. Open
 * ones are flagged. Renders nothing when there are none.
 */
export function RecentProjects({ className }: { className?: string }) {
  const { t } = useTranslation();
  const titleId = useId();
  const recents = useProjectsStore((s) => s.recents);
  // Times are relative to when the screen appeared (no ticking clock).
  const [now] = useState(Date.now);
  useEffect(() => {
    void useProjectsStore.getState().loadRecents();
  }, []);
  if (recents.length === 0) return null;

  return (
    <section aria-labelledby={titleId} className={className}>
      <h2 id={titleId} className="mb-1 px-2 text-xs font-semibold text-muted-foreground uppercase">
        {t("projects.recent.title")}
      </h2>
      <ul aria-labelledby={titleId} className="flex flex-col">
        {recents.map((project) => (
          <RecentProjectItem key={project.id} project={project} now={now} />
        ))}
      </ul>
    </section>
  );
}
