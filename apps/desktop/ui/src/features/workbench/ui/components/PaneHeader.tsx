import type { IDockviewPanelHeaderProps } from "dockview-react";
import { Bookmark, Maximize2, Minimize2, X } from "lucide-react";
import { createContext, useContext, useId, type ComponentProps, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { SessionActivityBadge, useSubagentsActivity } from "@/features/agents";
import { paneKindNamed, togglePaneMaximized, usePaneMaximizeStore, type PaneHeaderFrameProps } from "@/features/layout";
import { ProviderIcon } from "@/features/providers";
import { RunControl } from "@/features/runs";
import { requestSaveForLater } from "@/features/session-sets";
import {
  activateSession,
  DangerousFlag,
  SessionRenameInput,
  sessionStatusText,
  useSessionLabel,
  useSessionsStore,
  useSessionsUiStore,
  type SessionView,
} from "@/features/sessions";
import { useShortcutTitle } from "@/shared/shortcuts";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { RenderBoundary } from "@/shared/ui/atoms/render-boundary";
import { closePane } from "../actions/paneGrid";

/** A header's row: its title takes what room is left and truncates. */
function HeaderRow({ className, children }: { className?: string; children: ReactNode }) {
  return <div className={cn("flex h-full min-w-0 flex-1 items-center gap-1.5 pr-1 pl-2 text-xs", className)}>{children}</div>;
}

/** What a header names, given the room its actions leave. */
function HeaderTitle({ children }: { children: ReactNode }) {
  return (
    <div data-pane-title="" className="flex min-w-0 flex-1 items-center gap-1.5">
      {children}
    </div>
  );
}

/** A header's actions: they never shrink, so however narrow the pane they all stay in view. */
function HeaderActions({ children }: { children: ReactNode }) {
  return (
    <div data-pane-actions="" className="flex shrink-0 items-center gap-1.5">
      {children}
    </div>
  );
}

/** A header's icon button. Pressing it does not start dragging the header. */
function HeaderButton({ onPress, ...button }: { onPress: () => void } & Omit<ComponentProps<typeof Button>, "onClick">) {
  return (
    <Button
      variant="ghost"
      size="icon-xs"
      onPointerDown={(event) => {
        event.stopPropagation();
      }}
      onClick={(event) => {
        event.stopPropagation();
        onPress();
      }}
      className="opacity-60 hover:opacity-100 focus-visible:opacity-100 aria-pressed:opacity-100"
      {...button}
    />
  );
}

/** Saves the header's session for later: it closes, to be opened again from the sidebar. */
function SaveForLaterButton({ sessionId, name }: { sessionId: string; name: string }) {
  const { t } = useTranslation();
  const label = t("sessionSets.later.saveNamed", { name });
  return (
    <HeaderButton
      aria-label={label}
      title={label}
      onPress={() => {
        requestSaveForLater(sessionId);
      }}
    >
      <Bookmark aria-hidden />
    </HeaderButton>
  );
}

/**
 * Closes the pane (never its session). `paneOf` is read on click: dockview may have moved the panel to another pane meanwhile.
 */
function ClosePaneButton({
  paneOf,
  name,
  label: closeLabel,
}: {
  paneOf: () => string;
  name: string | null;
  /** What closing it does, when it is not just the pane ("Close app.ts", "Close the diff"). */
  label?: string;
}) {
  const { t } = useTranslation();
  const label = closeLabel ?? (name ? t("workbench.panes.closeNamed", { name }) : t("workbench.panes.close"));
  const title = useShortcutTitle(label, "pane.close");
  return (
    <HeaderButton
      aria-label={label}
      title={title}
      onPress={() => {
        closePane(paneOf());
      }}
    >
      <X aria-hidden />
    </HeaderButton>
  );
}

/**
 * Maximizes the pane (the side panels and the other panes step aside) or restores it; the
 * shortcut (`pane.maximize`) and `Esc` restore too.
 */
function MaximizePaneButton({ paneOf, labels }: { paneOf: () => string; labels?: { maximize: string; restore: string } }) {
  const { t } = useTranslation();
  const maximizedPane = usePaneMaximizeStore((s) => s.paneId);
  const maximized = maximizedPane !== null && maximizedPane === paneOf();
  const label = maximized ? (labels?.restore ?? t("workbench.panes.restore")) : (labels?.maximize ?? t("workbench.panes.maximize"));
  const title = useShortcutTitle(label, "pane.maximize");
  return (
    <HeaderButton
      aria-label={label}
      aria-pressed={maximized}
      data-pane-maximize=""
      title={title}
      onPress={() => {
        togglePaneMaximized(paneOf());
      }}
    >
      {maximized ? <Minimize2 aria-hidden /> : <Maximize2 aria-hidden />}
    </HeaderButton>
  );
}

function SessionHeader({ session, paneOf }: { session: SessionView; paneOf: () => string }) {
  const { t } = useTranslation();
  const statusId = useId();
  const label = useSessionLabel(session);
  const subagents = useSubagentsActivity(session.id);
  const renaming = useSessionsUiStore((s) => s.renamingId === session.id && s.renameSurface === "pane");

  return (
    <HeaderRow>
      <HeaderTitle>
        <ProviderIcon provider={session.provider} />
        {renaming ? (
          <SessionRenameInput session={session} label={label} className="flex-1" />
        ) : (
          <button
            type="button"
            aria-describedby={statusId}
            title={label}
            onClick={() => {
              activateSession(session.id);
            }}
            onDoubleClick={() => {
              useSessionsUiStore.getState().startRename(session.id, "pane");
            }}
            className="min-w-0 flex-1 truncate text-left"
          >
            {label}
          </button>
        )}
      </HeaderTitle>
      <HeaderActions>
        <DangerousFlag session={session} />
        <span aria-hidden className="flex">
          <SessionActivityBadge session={session} variant="dot" />
        </span>
        <span id={statusId} hidden>
          {sessionStatusText(t, session.status, subagents)}
        </span>
        <RunControl sessionId={session.id} />
        <SaveForLaterButton sessionId={session.id} name={label} />
        <MaximizePaneButton paneOf={paneOf} />
        <ClosePaneButton paneOf={paneOf} name={label} />
      </HeaderActions>
    </HeaderRow>
  );
}

/** The pane a header belongs to, read when its buttons are pressed (dockview may have moved the panel). */
const PaneOf = createContext<() => string>(() => "");

/**
 * The frame a registered kind's header draws itself in (`@/layout` `PaneKind.Header`): its title,
 * its own actions, then Maximize and Close.
 */
function PaneHeaderFrame({ title, actions, closeLabel, closeName = null, maximizeLabels }: PaneHeaderFrameProps) {
  const paneOf = useContext(PaneOf);
  return (
    <HeaderRow>
      <HeaderTitle>{title}</HeaderTitle>
      <HeaderActions>
        {actions}
        <MaximizePaneButton paneOf={paneOf} {...(maximizeLabels ? { labels: maximizeLabels } : {})} />
        <ClosePaneButton paneOf={paneOf} name={closeName} {...(closeLabel !== undefined ? { label: closeLabel } : {})} />
      </HeaderActions>
    </HeaderRow>
  );
}

/**
 * The slim header of a pane: provider, session name (double-click renames), dangerous-mode flag,
 * status dot, the Run control, "Save for later" and a button that closes the pane. A registered kind's pane (a file,
 * the diff, a run…) draws its own title and actions in the same frame. Dragging it onto another pane
 * swaps them, onto an edge moves the pane. One that cannot be drawn still maximizes and closes.
 */
export function PaneHeader(props: IDockviewPanelHeaderProps) {
  const { t } = useTranslation();
  return (
    <RenderBoundary
      resetKeys={[props.api, props.params]}
      fallback={() => <UntitledHeader paneOf={() => props.api.group.id}>{t("layout.failed.pane")}</UntitledHeader>}
    >
      <PaneHeaderContent {...props} />
    </RenderBoundary>
  );
}

/** The header of a pane with nothing to name: what it says, then Maximize and Close. */
function UntitledHeader({ paneOf, children }: { paneOf: () => string; children: ReactNode }) {
  return (
    <HeaderRow className="text-muted-foreground">
      <HeaderTitle>
        <span className="min-w-0 flex-1 truncate">{children}</span>
      </HeaderTitle>
      <HeaderActions>
        <MaximizePaneButton paneOf={paneOf} />
        <ClosePaneButton paneOf={paneOf} name={null} />
      </HeaderActions>
    </HeaderRow>
  );
}

function PaneHeaderContent({ api }: IDockviewPanelHeaderProps) {
  const { t } = useTranslation();
  const session = useSessionsStore((s) => s.sessions.find((x) => x.id === api.id));
  const paneOf = () => api.group.id;
  const kind = paneKindNamed(api.component);
  if (kind) {
    return (
      <PaneOf value={paneOf}>
        <kind.Header panelId={api.id} params={api.getParameters()} Frame={PaneHeaderFrame} />
      </PaneOf>
    );
  }

  if (!session) return <UntitledHeader paneOf={paneOf}>{t("workbench.panes.empty")}</UntitledHeader>;
  return <SessionHeader session={session} paneOf={paneOf} />;
}
