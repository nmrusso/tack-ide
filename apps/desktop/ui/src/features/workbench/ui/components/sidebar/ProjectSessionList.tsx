import { X } from "lucide-react";
import { useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import { isAgentActive, SessionActivityBadge, showSession, SubagentCounter, useAgentsStore, useSubagentsActivity } from "@/features/agents";
import type { ProjectView } from "@/bindings";
import { SessionInboxBadge } from "@/features/inbox";
import { WorktreeLabel } from "@/features/projects";
import { ProviderIcon } from "@/features/providers";
import { PullRequestBadge } from "@/features/pulls";
import { requestSaveForLater } from "@/features/session-sets";
import {
  closeSession,
  DangerousFlag,
  focusAfterMenu,
  readableNameStyle,
  restartSession,
  SessionRenameInput,
  sessionLocationOf,
  sessionStatusText,
  sessionWorktreeOf,
  useSessionDragStore,
  useSessionLabel,
  useSessionLocationStore,
  useSessionsStore,
  useSessionsUiStore,
  useSidebarOrder,
  type SessionView,
} from "@/features/sessions";
import { cn } from "@/shared/lib/utils";
import { matchesShortcut, sessionSlotShortcut, useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/shared/ui/atoms/context-menu";
import { SessionWorkflowProgress } from "@/features/workflows";
import { RowDetails } from "./RowDetails";
import { SessionSubagentList } from "./SessionSubagentList";
import { useSessionSidebarSlots } from "./sidebarSlots";
import { useSessionDrag } from "../../hooks/useSessionDrag";

interface SessionItemProps {
  session: SessionView;
  /** Position in the whole sidebar (0-based); the first nine have an `Alt+N` shortcut. */
  index: number;
}

/**
 * The session's plan progress (`3/8`), read where its agent works: once per place, then again only
 * when its artifacts change (never on a status change).
 */
function SessionPlanProgress({ session }: { session: SessionView }) {
  const location = useSessionLocationStore((s) => s.locations[session.id]);
  return (
    <SessionWorkflowProgress
      sessionId={session.id}
      location={{ root: location?.cwd ?? session.cwd, branch: location?.branch ?? null, sessionName: session.name ?? null }}
    />
  );
}

/**
 * One session in the sidebar: provider icon, name, status dot (its tooltip says why it waits), then
 * compact badges — the requests waiting in the inbox (a click opens them), a red flag when it runs in a
 * dangerous mode, the worktree its work landed in (not the main one), its branch's pull request (`#N`,
 * CI, review), active subagents, plan progress (`3/8`). When they do not fit beside the name's readable
 * part they go whole to a line below it (the worktree's label alone gives way); the name's tooltip is all
 * of it. The dot counts what its subagents do (`SessionActivityBadge`). Then a close button over the row's end on hover. Its subagents are nested below. A click shows it in the focused pane, focuses its terminal and clears its subagent
 * selection; double-click or the rename shortcut renames it inline; dragging it reorders it within
 * its project or drops it on a pane. Right-click: rename, restart, clear its finished subagents, save for later, close.
 */
function SessionItem({ session, index }: SessionItemProps) {
  const { t } = useTranslation();
  const statusId = useId();
  const label = useSessionLabel(session);
  const active = useSessionsStore((s) => s.activeId === session.id);
  const renaming = useSessionsUiStore((s) => s.renamingId === session.id && s.renameSurface === "sidebar");
  const dropTarget = useSessionDragStore(
    (s) => s.drag?.target?.kind === "reorder" && s.drag.target.overId === session.id,
  );
  const { onPointerDown, wasDragged } = useSessionDrag(session);
  const { RowMark } = useSessionSidebarSlots();
  const subagents = useSubagentsActivity(session.id);
  const closeLabel = t("sessions.item.close", { name: label });
  const goToTitle = useShortcutTitle(label, sessionSlotShortcut(index));
  const closeTitle = useShortcutTitle(closeLabel, active ? "session.close" : null);
  /** Asked in the menu, done once it has closed: its focus trap would take the keyboard from a field or a dialog. */
  const afterMenu = useRef<"rename" | "saveForLater" | null>(null);
  const subagentSelected = useAgentsStore((s) => s.selected?.sessionId === session.id);
  const hasFinishedSubagents = useAgentsStore((s) => (s.runs[session.id] ?? []).some((run) => !isAgentActive(run)));
  const location = useSessionLocationStore((s) => s.locations[session.id]);

  return (
    <li
      data-session-item=""
      data-session-id={session.id}
      data-project-id={session.projectId}
      className={cn("flex min-w-0 flex-col rounded-sm", dropTarget && "ring-1 ring-primary")}
    >
      <ContextMenu>
        <ContextMenuTrigger asChild>
          <div
            className={cn(
              "group relative flex min-w-0 flex-wrap items-center gap-x-1 rounded-sm pr-0.5 select-none",
              active && (subagentSelected ? "bg-accent/50 text-foreground" : "bg-accent text-foreground"),
            )}
          >
            {renaming ? (
              <div className="flex min-w-0 flex-1 items-center gap-1.5 px-1 py-0.5">
                <ProviderIcon provider={session.provider} />
                <SessionRenameInput session={session} label={label} className="flex-1" />
              </div>
            ) : (
              <button
                type="button"
                aria-current={active ? "true" : undefined}
                aria-describedby={statusId}
                title={goToTitle}
                onPointerDown={onPointerDown}
                onClick={() => {
                  if (!wasDragged()) showSession(session.id);
                }}
                onDoubleClick={() => {
                  useSessionsUiStore.getState().startRename(session.id, "sidebar");
                }}
                onKeyDown={(event) => {
                  if (!matchesShortcut("session.rename", event.nativeEvent)) return;
                  // This item's session, not the active one: handled here, before the global dispatcher.
                  event.preventDefault();
                  event.stopPropagation();
                  useSessionsUiStore.getState().startRename(session.id, "sidebar");
                }}
                // Never under ~16 characters of its name (plus its icon and dot): the details wrap first.
                style={readableNameStyle(label)}
                className="flex min-w-[calc(var(--name-chars)*0.95ch+2.25rem)] grow-[3] basis-[calc(var(--name-chars)*0.95ch+2.25rem)] items-center gap-1.5 rounded-sm px-1 py-0.5 text-left text-sm text-muted-foreground hover:text-foreground aria-[current=true]:text-foreground"
              >
                <ProviderIcon provider={session.provider} />
                <span className="min-w-0 truncate">{label}</span>
                {/* Decorative here (the item's description says it); its tooltip gives the reason. */}
                <span aria-hidden className="flex">
                  <SessionActivityBadge session={session} variant="dot" />
                </span>
              </button>
            )}
            <SessionInboxBadge sessionId={session.id} className="ml-auto" />
            <RowDetails
              place={
                <WorktreeLabel
                  projectId={session.projectId}
                  path={sessionLocationOf(session, location)}
                  labelKey="projects.worktrees.session.worksIn"
                />
              }
            >
              {RowMark && <RowMark sessionId={session.id} className="px-0.5" />}
              <DangerousFlag session={session} />
              <PullRequestBadge
                projectId={session.projectId}
                path={sessionWorktreeOf(session, location)}
                className="shrink-0"
              />
              <SubagentCounter sessionId={session.id} className="shrink-0 px-0" />
              <SessionPlanProgress session={session} />
            </RowDetails>
            <span id={statusId} hidden>
              {sessionStatusText(t, session.status, subagents)}
            </span>
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={closeLabel}
              title={closeTitle}
              onClick={() => {
                void closeSession(session.id);
              }}
              // Over the row's end, so it takes no room from the name while hidden.
              className="absolute top-0 right-0 bg-sidebar opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
            >
              <X aria-hidden />
            </Button>
          </div>
        </ContextMenuTrigger>
        <ContextMenuContent
          aria-label={t("sessions.menu.label", { name: label })}
          onCloseAutoFocus={(event) => {
            event.preventDefault();
            const action = afterMenu.current;
            afterMenu.current = null;
            if (action === "rename") useSessionsUiStore.getState().startRename(session.id, "sidebar");
            else focusAfterMenu();
            if (action === "saveForLater") requestSaveForLater(session.id);
          }}
        >
          <ContextMenuItem
            onSelect={() => {
              afterMenu.current = "rename";
            }}
          >
            {t("sessions.menu.rename")}
          </ContextMenuItem>
          <ContextMenuItem onSelect={() => void restartSession(session.id)}>{t("sessions.menu.restart")}</ContextMenuItem>
          <ContextMenuItem
            disabled={!hasFinishedSubagents}
            onSelect={() => void useAgentsStore.getState().dismissFinished(session.id)}
          >
            {t("agents.sidebar.clearFinishedMenu")}
          </ContextMenuItem>
          <ContextMenuSeparator />
          <ContextMenuItem
            onSelect={() => {
              afterMenu.current = "saveForLater";
            }}
          >
            {t("sessionSets.later.save")}
          </ContextMenuItem>
          <ContextMenuItem onSelect={() => void closeSession(session.id)}>{t("sessions.menu.close")}</ContextMenuItem>
        </ContextMenuContent>
      </ContextMenu>
      <SessionSubagentList sessionId={session.id} sessionLabel={label} />
    </li>
  );
}

/** A project's sessions in the sidebar, in their order. */
export function ProjectSessionList({ project }: { project: ProjectView }) {
  const { t } = useTranslation();
  const ordered = useSidebarOrder();
  const sessions = ordered.filter((session) => session.projectId === project.id);

  if (sessions.length === 0) {
    return <p className="text-xs text-muted-foreground">{t("projects.group.noSessions")}</p>;
  }
  return (
    <ul aria-label={t("sessions.sidebar.label", { project: project.name })} className="flex flex-col gap-0.5">
      {sessions.map((session) => (
        <SessionItem key={session.id} session={session} index={ordered.indexOf(session)} />
      ))}
    </ul>
  );
}
