import type { IDockviewPanelProps } from "dockview-react";
import { CircleAlert, Eye, Globe, Play, RotateCcw, Send, Square, X } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useProjectsStore } from "@/features/projects";
import type { RunView } from "@/features/runs/domain/types";
import { runTerminalKey } from "@/features/runs/domain/runIds";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { hasFailedExit, isRunLive } from "@/features/runs/domain/runs";
import type { RunPanelParams } from "@/features/runs/ui/actions/runPanels";
import { cn } from "@/shared/lib/utils";
import { KeyHint } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuSeparator, ContextMenuTrigger } from "@/shared/ui/atoms/context-menu";
import { StatusDot } from "@/shared/ui/atoms/status-dot";
import {
  TerminalView,
  copyTerminalSelection,
  copyTerminalText,
  selectAllInTerminal,
  terminalSelection,
} from "@/features/terminals";
import { openRunPreview, restartRunById, stopRunById } from "../actions/runActions";
import { RUN_STATUS_TONE, runStatusText, shortUrl, useRunOwner, useRunSession, useRunTitle } from "../hooks/runText";
import { sendRunToSession } from "../actions/sendRunOutput";

/** A run's status dot and words, and its exit code once it ended. */
function RunStatus({ run, className }: { run: RunView; className?: string }) {
  const { t } = useTranslation();
  return (
    <span role="status" className={cn("flex min-w-0 items-center gap-1.5", className)}>
      <StatusDot size="md" tone={RUN_STATUS_TONE[run.status]} />
      <span className="truncate">{runStatusText(t, run)}</span>
    </span>
  );
}

/** Start / Stop / Restart, port, URL and "Open preview" of a run. */
function RunToolbar({ run }: { run: RunView }) {
  const { t } = useTranslation();
  const owner = useRunOwner(run);
  const live = isRunLive(run);
  return (
    <div
      role="toolbar"
      aria-label={t("runs.pane.label", { name: run.name })}
      className="flex min-w-0 shrink-0 flex-wrap items-center gap-x-1.5 gap-y-0.5 border-b border-border px-2 py-1 text-xs"
    >
      <RunStatus run={run} className="shrink-0 text-muted-foreground" />
      <span className="min-w-0 max-w-64 truncate text-muted-foreground" title={owner.text}>
        {t("runs.pane.owner", { owner: owner.text })}
      </span>
      {run.port !== null && (
        <span className="shrink-0 rounded-sm bg-muted px-1 font-mono text-[11px] text-muted-foreground">
          {t("runs.pane.port", { port: run.port })}
        </span>
      )}
      {run.url !== null && (
        <button
          type="button"
          title={t("runs.pane.urlChip", { url: run.url })}
          aria-label={t("runs.pane.urlChip", { url: run.url })}
          onClick={() => {
            openRunPreview(run.id);
          }}
          className="flex min-w-0 max-w-64 shrink-0 items-center gap-1 rounded-sm bg-sky-500/10 px-1.5 font-mono text-[11px] text-sky-500 hover:bg-sky-500/20"
        >
          <Globe aria-hidden className="size-3 shrink-0" />
          <span className="truncate">{shortUrl(run.url)}</span>
        </button>
      )}
      <span className="flex-1" />
      {live ? (
        <Button
          variant="ghost"
          size="xs"
          disabled={run.status !== "running"}
          onClick={() => {
            void stopRunById(run.id);
          }}
        >
          <Square aria-hidden className="fill-current text-destructive" />
          {t("runs.pane.stop")}
        </Button>
      ) : (
        <Button
          variant="ghost"
          size="xs"
          onClick={() => {
            void restartRunById(run.id);
          }}
        >
          <Play aria-hidden className="fill-current text-success" />
          {t("runs.pane.start")}
        </Button>
      )}
      {live && (
        <Button
          variant="ghost"
          size="xs"
          disabled={run.status === "restarting"}
          onClick={() => {
            void restartRunById(run.id);
          }}
        >
          <RotateCcw aria-hidden />
          {t("runs.pane.restart")}
        </Button>
      )}
      <SendButton run={run} />
      <Button
        variant="ghost"
        size="xs"
        disabled={run.url === null || !live}
        onClick={() => {
          openRunPreview(run.id);
        }}
      >
        <Eye aria-hidden />
        {t("runs.pane.openPreview")}
      </Button>
    </div>
  );
}

/** "Send to <session>": the selection in the run's terminal, else its output, into the session's prompt. */
function SendButton({ run }: { run: RunView }) {
  const { t } = useTranslation();
  const session = useRunSession(run);
  const title = session ? t("runs.send.buttonTitle", { session: session.name }) : t("runs.send.buttonTitlePick");
  return (
    <Button
      variant="ghost"
      size="xs"
      title={title}
      onClick={() => {
        void sendRunToSession(run.id, "auto");
      }}
    >
      <Send aria-hidden />
      {session ? t("runs.send.button", { session: session.name }) : t("runs.send.buttonPick")}
    </Button>
  );
}

/**
 * After a non-zero exit: says so, with one click to send the error (its output) to the session.
 * Hidden for that exit once dismissed; a new exit shows it again.
 */
function FailureBanner({ run }: { run: RunView }) {
  const { t } = useTranslation();
  const session = useRunSession(run);
  const [dismissed, setDismissed] = useState<number | null>(null);
  if (!hasFailedExit(run) || (dismissed !== null && dismissed === run.endedAt)) return null;
  const text = t("runs.send.banner", { code: run.exitCode ?? 0 });
  return (
    <div
      role="alert"
      aria-label={text}
      className="flex min-w-0 shrink-0 items-center gap-2 border-b border-destructive/30 bg-destructive/10 px-2 py-1 text-xs"
    >
      <CircleAlert aria-hidden className="size-3.5 shrink-0 text-destructive" />
      <span className="shrink-0 font-medium">{text}</span>
      <Button
        variant="outline"
        size="xs"
        className="min-w-0"
        onClick={() => {
          void sendRunToSession(run.id, "output");
        }}
      >
        <Send aria-hidden />
        <span className="truncate">
          {session ? t("runs.send.bannerAction", { session: session.name }) : t("runs.send.bannerActionPick")}
        </span>
      </Button>
      <span className="flex-1" />
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={t("runs.send.bannerDismiss")}
        title={t("runs.send.bannerDismiss")}
        onClick={() => {
          setDismissed(run.endedAt ?? 0);
        }}
      >
        <X aria-hidden />
      </Button>
    </div>
  );
}

/**
 * The run terminal's right-click menu (also `Shift+F10` / the menu key): Copy, Copy all, Select all
 * and Send to the session. Closing it gives the keyboard back to the terminal.
 */
function RunTerminalMenu({ run, children }: { run: RunView; children: ReactNode }) {
  const { t } = useTranslation();
  const session = useRunSession(run);
  const key = runTerminalKey(run.id);
  const [selected, setSelected] = useState(false);
  const sendLabel =
    session === null
      ? t("runs.send.menuPick")
      : selected
        ? t("runs.send.menuSelection", { session: session.name })
        : hasFailedExit(run)
          ? t("runs.send.menuError", { session: session.name })
          : t("runs.send.menuOutput", { session: session.name });
  return (
    <ContextMenu
      onOpenChange={(open) => {
        if (open) setSelected(terminalSelection(key) !== "");
      }}
    >
      <ContextMenuTrigger asChild>{children}</ContextMenuTrigger>
      <ContextMenuContent
        aria-label={t("runs.pane.label", { name: run.name })}
        onCloseAutoFocus={(event) => {
          event.preventDefault();
          useRunsStore.getState().requestFocus(run.id);
        }}
      >
        <ContextMenuItem
          disabled={!selected}
          onSelect={() => {
            void copyTerminalSelection(key);
          }}
        >
          {t("terminals.menu.copy")}
          <KeyHint shortcut="terminal.copy" aria-hidden />
        </ContextMenuItem>
        <ContextMenuItem
          onSelect={() => {
            void copyTerminalText(key);
          }}
        >
          {t("terminals.menu.copyAll")}
        </ContextMenuItem>
        <ContextMenuItem
          onSelect={() => {
            selectAllInTerminal(key);
          }}
        >
          {t("terminals.menu.selectAll")}
        </ContextMenuItem>
        <ContextMenuSeparator />
        <ContextMenuItem
          onSelect={() => {
            void sendRunToSession(run.id, "auto");
          }}
        >
          {sendLabel}
        </ContextMenuItem>
      </ContextMenuContent>
    </ContextMenu>
  );
}

/**
 * A run's pane (TECHNICAL.md §3.5 Runs): its terminal (plain, read/write: the same xterm across
 * restarts, hidden — never unmounted — while its project is not shown) under a toolbar with its
 * status, exit code, port, URL and Start / Stop / Restart / Send to session / Open preview, a banner
 * after a failed exit, and a right-click menu to copy or send what it shows.
 */
export function RunPane({ api, params }: IDockviewPanelProps<RunPanelParams>) {
  const { t } = useTranslation();
  const run = useRunsStore((s) => s.runs.find((r) => r.id === params.runId));
  const title = useRunTitle(run);
  useEffect(() => {
    api.setTitle(title);
  }, [api, title]);
  const visible = useProjectsStore((s) => s.activeProjectId === run?.projectId);
  const focused = useRunsStore((s) => s.focusedRunId === params.runId);
  // Only the focused run's pane follows the focus requests: a request re-renders no other run pane.
  const focusRequest = useRunsStore((s) => (s.focusedRunId === params.runId ? s.focusRequest : 0));

  if (!run) {
    return <p className="p-4 text-sm text-muted-foreground">{t("runs.pane.gone")}</p>;
  }
  return (
    <div data-run-pane={run.id} className="flex h-full w-full flex-col bg-background">
      <RunToolbar run={run} />
      <FailureBanner run={run} />
      <RunTerminalMenu run={run}>
        <div className="relative min-h-0 flex-1">
          <TerminalView terminalKey={runTerminalKey(run.id)} visible={visible} focused={focused} focusRequest={focusRequest} />
        </div>
      </RunTerminalMenu>
    </div>
  );
}
