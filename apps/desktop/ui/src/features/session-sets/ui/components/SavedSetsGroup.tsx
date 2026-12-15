import { ArchiveRestore, Pencil, Trash2 } from "lucide-react";
import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { useShallow } from "zustand/react/shallow";
import type { ProjectView } from "@/bindings";
import { focusAfterMenu, useSessionsStore } from "@/features/sessions";
import { isSetActive } from "@/features/session-sets/domain/sessionSets";
import type { SessionSetView } from "@/features/session-sets/domain/types";
import { useSessionSetsStore } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { useNow } from "@/shared/hooks/useNow";
import { formatDateTime, formatRelativeTime } from "@/shared/lib/relativeTime";
import { Button } from "@/shared/ui/atoms/button";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/shared/ui/atoms/context-menu";
import { requestRestoreSet } from "../actions/sessionSetActions";
import { useGroupFold } from "../hooks/useGroupFold";
import { FoldableGroup } from "./FoldableGroup";

type MenuAction = "restore" | "restoreForget" | "rename" | "delete";
const RESTORE_ACTIONS: readonly MenuAction[] = ["restore", "restoreForget"];
const EDIT_ACTIONS: readonly MenuAction[] = ["rename", "delete"];

function runAction(set: SessionSetView, action: MenuAction): void {
  const { openDialog } = useSessionSetsStore.getState();
  switch (action) {
    case "restore":
      requestRestoreSet(set.id, false);
      return;
    case "restoreForget":
      requestRestoreSet(set.id, true);
      return;
    case "rename":
      openDialog({ kind: "rename", setId: set.id });
      return;
    case "delete":
      openDialog({ kind: "delete", setId: set.id });
      return;
  }
}

/**
 * One saved set: its name (and "Open" while its sessions are), how many sessions it holds and when
 * it was saved; Restore, rename and delete buttons, and a right-click menu that adds "Restore and
 * forget".
 */
function SavedSetRow({ set, active, now }: { set: SessionSetView; active: boolean; now: number }) {
  const { t, i18n } = useTranslation();
  // Run once the menu has closed: its focus trap would take the keyboard from a dialog.
  const afterMenu = useRef<MenuAction | null>(null);
  const restoreLabel = t("sessionSets.group.restore", { name: set.name });
  const renameLabel = t("sessionSets.group.rename", { name: set.name });
  const deleteLabel = t("sessionSets.group.delete", { name: set.name });

  return (
    <li aria-label={set.name}>
      <ContextMenu>
        <ContextMenuTrigger asChild>
          <div className="group relative flex min-w-0 items-center rounded-sm px-1 py-0.5 hover:bg-accent/50">
            <div className="flex min-w-0 flex-1 flex-col">
              <div className="flex min-w-0 items-center gap-1.5">
                <span title={set.name} className="truncate text-sm text-muted-foreground group-hover:text-foreground">
                  {set.name}
                </span>
                {active && (
                  <span
                    title={t("sessionSets.group.activeHint")}
                    className="shrink-0 rounded bg-primary/15 px-1 text-[0.65rem] font-medium text-primary"
                  >
                    {t("sessionSets.group.active")}
                  </span>
                )}
              </div>
              <div className="flex min-w-0 gap-2 text-xs text-muted-foreground">
                <span className="shrink-0">{t("sessionSets.group.count", { count: set.sessionCount })}</span>
                <time
                  className="truncate"
                  dateTime={new Date(set.updatedAt).toISOString()}
                  title={formatDateTime(set.updatedAt, i18n.language)}
                >
                  {t("sessionSets.group.saved", { when: formatRelativeTime(set.updatedAt, now, i18n.language) })}
                </time>
              </div>
            </div>
            {/* Over the row's end while hovered or focused, so they take no room from the name. */}
            <div className="absolute top-1/2 right-0.5 flex -translate-y-1/2 gap-0.5 rounded-sm bg-sidebar opacity-0 group-focus-within:opacity-100 group-hover:opacity-100">
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={restoreLabel}
                title={restoreLabel}
                onClick={() => {
                  runAction(set, "restore");
                }}
              >
                <ArchiveRestore aria-hidden />
              </Button>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={renameLabel}
                title={renameLabel}
                onClick={() => {
                  runAction(set, "rename");
                }}
              >
                <Pencil aria-hidden />
              </Button>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={deleteLabel}
                title={deleteLabel}
                onClick={() => {
                  runAction(set, "delete");
                }}
              >
                <Trash2 aria-hidden />
              </Button>
            </div>
          </div>
        </ContextMenuTrigger>
        <ContextMenuContent
          aria-label={t("sessionSets.group.menuLabel", { name: set.name })}
          onCloseAutoFocus={(event) => {
            event.preventDefault();
            const action = afterMenu.current;
            afterMenu.current = null;
            if (action) runAction(set, action);
            else focusAfterMenu();
          }}
        >
          {RESTORE_ACTIONS.map((action) => (
            <ContextMenuItem
              key={action}
              onSelect={() => {
                afterMenu.current = action;
              }}
            >
              {t(`sessionSets.setMenu.${action}`)}
            </ContextMenuItem>
          ))}
          <ContextMenuSeparator />
          {EDIT_ACTIONS.map((action) => (
            <ContextMenuItem
              key={action}
              onSelect={() => {
                afterMenu.current = action;
              }}
            >
              {t(`sessionSets.setMenu.${action}`)}
            </ContextMenuItem>
          ))}
        </ContextMenuContent>
      </ContextMenu>
    </li>
  );
}

/**
 * "Saved sets" under a project's sessions in the sidebar (TECHNICAL.md §3.5 "Session sets"): folded
 * until unfolded, its header counting them; each set, most recently saved first. Nothing shows while
 * the project has none.
 */
export function SavedSetsGroup({ project, sets }: { project: ProjectView; sets: readonly SessionSetView[] }) {
  const { t } = useTranslation();
  const { unfolded, toggle } = useGroupFold(project.id, "sets");
  const openIds = useSessionsStore(
    useShallow((s) => s.sessions.filter((session) => session.projectId === project.id).map((session) => session.id)),
  );
  // "Saved 5 minutes ago" moves on by the minute.
  const now = useNow(60_000);
  if (sets.length === 0) return null;
  const open = new Set(openIds);

  return (
    <FoldableGroup
      title={t("sessionSets.group.title")}
      count={sets.length}
      unfolded={unfolded}
      onToggle={toggle}
      toggleLabel={t(unfolded ? "sessionSets.group.collapse" : "sessionSets.group.expand", { project: project.name })}
      listLabel={t("sessionSets.group.label", { project: project.name })}
    >
      {sets.map((set) => (
        <SavedSetRow key={set.id} set={set} active={isSetActive(set, open)} now={now} />
      ))}
    </FoldableGroup>
  );
}
