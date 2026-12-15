import { ChevronDown, ChevronRight, Play, RotateCcw, Send, Square, X } from "lucide-react";
import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { formatDuration } from "@/shared/lib/format";
import type { RunView } from "@/features/runs/domain/types";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { hasFailedExit, isRunLive, liveRuns } from "@/features/runs/domain/runs";
import { useNow } from "@/shared/hooks/useNow";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuSeparator, ContextMenuTrigger } from "@/shared/ui/atoms/context-menu";
import { StatusDot } from "@/shared/ui/atoms/status-dot";
import { forgetRunById, goToRun, restartRunById, stopAllRuns, stopRunById } from "../actions/runActions";
import { RunSendPicker } from "./RunSendPicker";
import { RUN_STATUS_TONE, runStatusText, shortUrl, useRunOwner, useRunSession } from "../hooks/runText";
import { sendRunToSession } from "../actions/sendRunOutput";

/**
 * One run in the Running section: status dot, configuration, owner (session › subagent), port or
 * URL and uptime; a click goes to it (its pane and preview, its owner as the context). Stop and
 * Restart while it runs; Start again and Remove once it ended, and Send the error after a failed exit;
 * the same in its right-click menu.
 */
function RunningRow({ run, now }: { run: RunView; now: number }) {
  const { t, i18n } = useTranslation();
  const owner = useRunOwner(run);
  const session = useRunSession(run);
  const live = isRunLive(run);
  const failed = hasFailedExit(run);
  const sendError = session
    ? t("runs.send.rowError", { name: run.name, session: session.name })
    : t("runs.send.rowErrorPick", { name: run.name });
  const status = runStatusText(t, run);
  const uptime = live && run.startedAt !== null ? t("runs.running.uptime", { time: formatDuration(now - run.startedAt, i18n.language) }) : null;
  const where = run.url !== null ? shortUrl(run.url) : run.port !== null ? t("runs.pane.port", { port: run.port }) : null;
  return (
    <ContextMenu>
      <ContextMenuTrigger asChild>
        <li data-run-id={run.id} className="group flex min-w-0 items-center gap-0.5 rounded-sm hover:bg-accent/50">
          <button
            type="button"
            aria-label={t("runs.running.rowLabel", { name: run.name, owner: owner.text, status })}
            title={t("runs.running.goTo", { name: run.name })}
            onClick={() => {
              goToRun(run.id);
            }}
            className="flex min-w-0 flex-1 flex-col items-stretch rounded-sm px-1 py-0.5 text-left"
          >
            <span className="flex min-w-0 items-center gap-1.5 text-xs">
              <StatusDot tone={RUN_STATUS_TONE[run.status]} />
              <span className="min-w-0 truncate font-medium">{run.name}</span>
              {uptime !== null && <span className="ml-auto shrink-0 text-[10px] text-muted-foreground">{uptime}</span>}
              {!live && <span className="ml-auto shrink-0 truncate text-[10px] text-muted-foreground">{status}</span>}
            </span>
            <span className="flex min-w-0 items-center gap-1.5 pl-3 text-[10px] text-muted-foreground">
              <span className="min-w-0 truncate">{owner.text}</span>
              {where !== null && <span className="ml-auto shrink-0 font-mono text-sky-500">{where}</span>}
            </span>
          </button>
          {live ? (
            <>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t("runs.running.restart", { name: run.name })}
                title={t("runs.running.restart", { name: run.name })}
                disabled={run.status === "restarting"}
                onClick={() => {
                  void restartRunById(run.id);
                }}
              >
                <RotateCcw aria-hidden />
              </Button>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t("runs.running.stop", { name: run.name })}
                title={t("runs.running.stop", { name: run.name })}
                disabled={run.status !== "running"}
                onClick={() => {
                  void stopRunById(run.id);
                }}
              >
                <Square aria-hidden className="fill-current text-destructive" />
              </Button>
            </>
          ) : (
            <>
              {failed && (
                <Button
                  variant="ghost"
                  size="icon-xs"
                  aria-label={sendError}
                  title={sendError}
                  onClick={() => {
                    void sendRunToSession(run.id, "output");
                  }}
                >
                  <Send aria-hidden className="text-destructive" />
                </Button>
              )}
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t("runs.running.start", { name: run.name })}
                title={t("runs.running.start", { name: run.name })}
                onClick={() => {
                  void restartRunById(run.id);
                }}
              >
                <Play aria-hidden className="fill-current text-success" />
              </Button>
              <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t("runs.running.forget", { name: run.name })}
                title={t("runs.running.forget", { name: run.name })}
                onClick={() => {
                  void forgetRunById(run.id);
                }}
              >
                <X aria-hidden />
              </Button>
            </>
          )}
        </li>
      </ContextMenuTrigger>
      <RunRowMenu run={run} sendLabel={failed ? sendError : null} />
    </ContextMenu>
  );
}

/** A Running row's right-click menu (also `Shift+F10`): the row's actions, and Send the error after a failed exit. */
function RunRowMenu({ run, sendLabel }: { run: RunView; sendLabel: string | null }) {
  const { t } = useTranslation();
  const live = isRunLive(run);
  return (
    <ContextMenuContent aria-label={t("runs.running.menu", { name: run.name })}>
      <ContextMenuItem
        onSelect={() => {
          goToRun(run.id);
        }}
      >
        {t("runs.running.goTo", { name: run.name })}
      </ContextMenuItem>
      {sendLabel !== null && (
        <ContextMenuItem
          onSelect={() => {
            void sendRunToSession(run.id, "output");
          }}
        >
          {sendLabel}
        </ContextMenuItem>
      )}
      <ContextMenuSeparator />
      {live ? (
        <>
          <ContextMenuItem
            disabled={run.status === "restarting"}
            onSelect={() => {
              void restartRunById(run.id);
            }}
          >
            {t("runs.running.restart", { name: run.name })}
          </ContextMenuItem>
          <ContextMenuItem
            disabled={run.status !== "running"}
            onSelect={() => {
              void stopRunById(run.id);
            }}
          >
            {t("runs.running.stop", { name: run.name })}
          </ContextMenuItem>
        </>
      ) : (
        <>
          <ContextMenuItem
            onSelect={() => {
              void restartRunById(run.id);
            }}
          >
            {t("runs.running.start", { name: run.name })}
          </ContextMenuItem>
          <ContextMenuItem
            onSelect={() => {
              void forgetRunById(run.id);
            }}
          >
            {t("runs.running.forget", { name: run.name })}
          </ContextMenuItem>
        </>
      )}
    </ContextMenuContent>
  );
}

/**
 * The sidebar's Running section (TECHNICAL.md §3.5 Runs), all projects: a count of the live runs
 * on its header (seen whatever session shows), Stop all, and one row per run — live ones, then the
 * ended ones not removed yet. Nothing while there is no run.
 */
export function RunningSection() {
  const { t } = useTranslation();
  const runs = useRunsStore((s) => s.runs);
  const [open, setOpen] = useState(true);
  const listId = useId();
  const now = useNow(1_000);
  // The picker for a run whose session closed (it asks from the pane, the menu or a row).
  if (runs.length === 0) return <RunSendPicker />;
  const live = liveRuns(runs);
  const ended = runs.filter((run) => !isRunLive(run));
  const ordered = [...live, ...ended];

  return (
    <section aria-label={t("runs.running.label")} className="flex flex-col gap-1">
      <RunSendPicker />
      <div className="flex items-center justify-between gap-2">
        <h2 className="flex">
        <button
          type="button"
          aria-expanded={open}
          aria-controls={listId}
          title={open ? t("runs.running.collapse") : t("runs.running.expand")}
          onClick={() => {
            setOpen((value) => !value);
          }}
          className="flex items-center gap-1 text-xs font-semibold tracking-wide whitespace-nowrap text-muted-foreground uppercase hover:text-foreground"
        >
          {open ? <ChevronDown aria-hidden className="size-3" /> : <ChevronRight aria-hidden className="size-3" />}
          {t("runs.running.title")}
          <span
            aria-label={t("runs.running.count", { count: live.length })}
            className={cn(
              "rounded-full px-1.5 text-[10px] leading-4 font-medium tracking-normal normal-case",
              live.length > 0 ? "bg-success/20 text-success" : "bg-muted text-muted-foreground",
            )}
          >
            {live.length}
          </span>
        </button>
        </h2>
        {live.length > 0 && (
          <Button
            variant="ghost"
            size="xs"
            aria-label={t("runs.running.stopAllLabel")}
            title={t("runs.running.stopAllLabel")}
            onClick={() => {
              void stopAllRuns();
            }}
            className="text-[11px] text-muted-foreground"
          >
            <Square aria-hidden className="fill-current text-destructive" />
            {t("runs.running.stopAll")}
          </Button>
        )}
      </div>
      {open && (
        <ul id={listId} aria-label={t("runs.running.title")} className="flex flex-col gap-0.5">
          {ordered.map((run) => (
            <RunningRow key={run.id} run={run} now={now} />
          ))}
        </ul>
      )}
    </section>
  );
}
