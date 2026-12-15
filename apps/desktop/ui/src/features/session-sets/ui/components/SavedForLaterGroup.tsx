import { useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView } from "@/bindings";
import { WorktreeLabel } from "@/features/projects";
import { ProviderIcon } from "@/features/providers";
import { focusAfterMenu, readableNameStyle } from "@/features/sessions";
import { savedSessionOf } from "@/features/session-sets/domain/sessionSets";
import type { SessionSetView } from "@/features/session-sets/domain/types";
import { useSessionSetsStore } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { useNow } from "@/shared/hooks/useNow";
import { formatDateTime, formatRelativeTime } from "@/shared/lib/relativeTime";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/shared/ui/atoms/context-menu";
import { openSavedSession } from "../actions/savedSessionActions";
import { useGroupFold } from "../hooks/useGroupFold";
import { FoldableGroup } from "./FoldableGroup";

type EditDialog = "rename" | "delete";
const EDIT_DIALOGS: readonly EditDialog[] = ["rename", "delete"];

/**
 * One session saved for later: its provider, its name, the worktree it worked in and when it was saved
 * (below the name when they do not fit beside it). A click or Enter opens it; right-click: open, rename,
 * delete.
 */
function SavedSessionRow({ set, now }: { set: SessionSetView; now: number }) {
  const { t, i18n } = useTranslation();
  const detailsId = useId();
  const opening = useSessionSetsStore((s) => s.opening.includes(set.id));
  /** The dialog to open once the menu has closed: its focus trap would take the keyboard from it. */
  const afterMenu = useRef<EditDialog | null>(null);
  const entry = savedSessionOf(set);
  if (!entry) return null;
  const when = formatRelativeTime(set.updatedAt, now, i18n.language, "narrow");
  const label = t("sessionSets.later.open", { name: set.name });

  return (
    <li>
      <ContextMenu>
        <ContextMenuTrigger asChild>
          <button
            type="button"
            aria-label={label}
            aria-describedby={detailsId}
            aria-disabled={opening}
            title={label}
            onClick={() => {
              void openSavedSession(set.id);
            }}
            className="flex w-full min-w-0 flex-wrap items-center gap-x-1.5 rounded-sm px-1 py-0.5 text-left text-sm text-muted-foreground hover:bg-accent/50 hover:text-foreground aria-disabled:opacity-60"
          >
            <span
              // Never under ~16 characters of its name (plus its icon): the details wrap first.
              style={readableNameStyle(set.name)}
              className="flex min-w-[calc(var(--name-chars)*0.95ch+1.25rem)] grow basis-[calc(var(--name-chars)*0.95ch+1.25rem)] items-center gap-1.5"
            >
              <ProviderIcon provider={entry.provider} />
              <span className="min-w-0 truncate">{set.name}</span>
            </span>
            <span id={detailsId} className="ml-auto flex min-w-0 items-center gap-1.5 text-[10px]">
              <WorktreeLabel
                projectId={set.projectId}
                path={entry.worktree ?? entry.cwd}
                labelKey="projects.worktrees.session.workedIn"
              />
              {opening ? (
                <span>{t("sessionSets.later.opening")}</span>
              ) : (
                <time
                  className="shrink-0 tabular-nums"
                  dateTime={new Date(set.updatedAt).toISOString()}
                  title={t("sessionSets.later.saved", { when: formatDateTime(set.updatedAt, i18n.language) })}
                >
                  {when}
                </time>
              )}
            </span>
          </button>
        </ContextMenuTrigger>
        <ContextMenuContent
          aria-label={t("sessionSets.later.menuLabel", { name: set.name })}
          onCloseAutoFocus={(event) => {
            event.preventDefault();
            const dialog = afterMenu.current;
            afterMenu.current = null;
            if (dialog) useSessionSetsStore.getState().openDialog({ kind: dialog, setId: set.id });
            else focusAfterMenu();
          }}
        >
          <ContextMenuItem
            disabled={opening}
            onSelect={() => {
              void openSavedSession(set.id);
            }}
          >
            {t("sessionSets.later.menu.open")}
          </ContextMenuItem>
          <ContextMenuSeparator />
          {EDIT_DIALOGS.map((dialog) => (
            <ContextMenuItem
              key={dialog}
              disabled={opening}
              onSelect={() => {
                afterMenu.current = dialog;
              }}
            >
              {t(`sessionSets.later.menu.${dialog}`)}
            </ContextMenuItem>
          ))}
        </ContextMenuContent>
      </ContextMenu>
    </li>
  );
}

/**
 * "Saved for later" under a project's sessions in the sidebar (TECHNICAL.md §3.5 "Session sets"): the
 * sessions put away one by one, most recently saved first; unfolded until folded. Nothing shows while
 * there are none.
 */
export function SavedForLaterGroup({ project, saved }: { project: ProjectView; saved: readonly SessionSetView[] }) {
  const { t } = useTranslation();
  const { unfolded, toggle } = useGroupFold(project.id, "later");
  // "2h ago" moves on by the minute.
  const now = useNow(60_000);
  if (saved.length === 0) return null;

  return (
    <FoldableGroup
      title={t("sessionSets.later.title")}
      count={saved.length}
      unfolded={unfolded}
      onToggle={toggle}
      toggleLabel={t(unfolded ? "sessionSets.later.collapse" : "sessionSets.later.expand", { project: project.name })}
      listLabel={t("sessionSets.later.label", { project: project.name })}
    >
      {saved.map((set) => (
        <SavedSessionRow key={set.id} set={set} now={now} />
      ))}
    </FoldableGroup>
  );
}
