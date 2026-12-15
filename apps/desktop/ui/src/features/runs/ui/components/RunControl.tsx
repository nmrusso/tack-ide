import { ChevronDown, Play, Settings2, Square } from "lucide-react";
import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import type { RunConfiguration } from "@/features/runs/domain/types";
import { useSessionRunContext, type RunContext } from "@/features/runs/ui/stores/runContext";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { chosenConfiguration, configurationsKey, isRunLive, NO_CONFIGURATIONS, runOf } from "@/features/runs/domain/runs";
import { agentLabel } from "@/features/agents";
import { useSessionsStore } from "@/features/sessions";
import { cn } from "@/shared/lib/utils";
import { shortcutTitle, useShortcutHint } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { StatusDot } from "@/shared/ui/atoms/status-dot";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/shared/ui/atoms/dropdown-menu";
import { ensureConfigurations, focusAfterRunMenu, openRunSettings, startRunIn, stopRunById } from "../actions/runActions";
import { RUN_STATUS_TONE, useWorktreeLabel } from "../hooks/runText";

/** One configuration in the Run menu: its name, where it comes from, and a dot when it runs here. */
function ConfigurationItem({
  configuration,
  context,
  running,
}: {
  configuration: RunConfiguration;
  context: RunContext;
  running: boolean;
}) {
  const { t } = useTranslation();
  return (
    <DropdownMenuItem
      onSelect={() => {
        void startRunIn(context, configuration.key);
      }}
      title={configuration.command}
    >
      <StatusDot tone={running ? RUN_STATUS_TONE.running : "none"} />
      <span className="min-w-0 flex-1 truncate">{configuration.name}</span>
      {running && <span className="sr-only">{t("runs.control.runningHere")}</span>}
      <span className="shrink-0 text-[10px] text-muted-foreground">{t(`runs.origin.${configuration.origin}`)}</span>
    </DropdownMenuItem>
  );
}

/**
 * A context's configurations as menu items (a dot on the ones running there; selecting one starts
 * it, or shows its run), then "Edit configurations…".
 */
export function ConfigurationMenuItems({ context }: { context: RunContext }) {
  const { t } = useTranslation();
  const listed = useRunsStore((s) => s.configurations[configurationsKey(context.projectId, context.worktree)]);
  const runs = useRunsStore((s) => s.runs);
  const configurations = listed?.items ?? NO_CONFIGURATIONS;
  const runsHere = new Set(
    runs
      .filter((r) => r.projectId === context.projectId && r.worktree === context.worktree && isRunLive(r))
      .map((r) => r.configurationKey),
  );
  return (
    <>
      {configurations.length === 0 && (
        <p role="status" className="px-2 py-1 text-muted-foreground">
          {listed === undefined || listed.state === "loading"
            ? t("runs.control.loading")
            : listed.state === "failed"
              ? t("runs.control.failed")
              : t("runs.control.none")}
        </p>
      )}
      {configurations.map((configuration) => (
        <ConfigurationItem
          key={configuration.key}
          configuration={configuration}
          context={context}
          running={runsHere.has(configuration.key)}
        />
      ))}
      <DropdownMenuSeparator />
      <DropdownMenuItem
        onSelect={() => {
          openRunSettings(context.projectId);
        }}
      >
        <Settings2 aria-hidden className="size-3.5" />
        {t("runs.control.edit")}
      </DropdownMenuItem>
    </>
  );
}

/**
 * The Run control of a session pane's header (TECHNICAL.md §3.5 Runs: runs follow the context):
 * ▶ starts the context's configuration (the chosen one) in its worktree — the session's, or the
 * selected subagent's — and ■ stops it while it runs there; the menu picks another configuration
 * (detected, `<package>: <script>` in a monorepo, or saved) and opens Project settings → Run.
 */
export function RunControl({ sessionId }: { sessionId: string }) {
  const { t } = useTranslation();
  const context = useSessionRunContext(sessionId);
  const projectId = context?.projectId ?? null;
  const worktree = context?.worktree ?? null;
  const listKey = projectId === null ? null : configurationsKey(projectId, worktree);
  const listed = useRunsStore((s) => (listKey === null ? undefined : s.configurations[listKey]));
  const chosenKey = useRunsStore((s) => (projectId === null ? undefined : s.chosen[projectId]));
  const runs = useRunsStore((s) => s.runs);
  const active = useSessionsStore((s) => s.activeId === sessionId);
  const startHint = useShortcutHint(active ? "run.start" : null);
  const stopHint = useShortcutHint(active ? "run.stop" : null);
  const worktreeLabel = useWorktreeLabel(projectId, worktree ?? "");

  useEffect(() => {
    if (projectId !== null) ensureConfigurations(projectId, worktree);
  }, [projectId, worktree]);

  if (!context) return null;
  const configurations = listed?.items ?? NO_CONFIGURATIONS;
  const chosen = chosenConfiguration(configurations, chosenKey);
  const run = chosen ? runOf(runs, context.projectId, chosen.key, context.worktree) : undefined;
  const live = run !== undefined && isRunLive(run);
  const mainLabel = chosen
    ? live
      ? t("runs.control.stop", { name: chosen.name })
      : t("runs.control.run", { name: chosen.name })
    : t("runs.control.runNothing");
  const mainHint = live ? stopHint : startHint;
  const where = context.subagent
    ? t("runs.control.inSubagent", { worktree: worktreeLabel, subagent: agentLabel(t, context.subagent) })
    : t("runs.control.inWorktree", { worktree: worktreeLabel });

  return (
    // Pressing it never starts dragging the pane header.
    <span
      role="group"
      aria-label={t("runs.control.label")}
      data-run-control=""
      className="flex shrink-0 items-center"
      onPointerDown={(event) => {
        event.stopPropagation();
      }}
    >
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={mainLabel}
        title={shortcutTitle(t, mainLabel, mainHint)}
        data-live={live}
        onClick={(event) => {
          event.stopPropagation();
          if (live) void stopRunById(run.id);
          else if (chosen) void startRunIn(context, chosen.key);
          else openRunSettings(context.projectId);
        }}
        className={cn(live ? "text-destructive" : "text-success")}
      >
        {live ? <Square aria-hidden className="fill-current" /> : <Play aria-hidden className="fill-current" />}
      </Button>
      <DropdownMenu
        onOpenChange={(open) => {
          if (open) void useRunsStore.getState().loadConfigurations(context.projectId, context.worktree);
        }}
      >
        <DropdownMenuTrigger asChild>
          <Button
            variant="ghost"
            size="xs"
            aria-label={t("runs.control.choose")}
            title={t("runs.control.choose")}
            className="max-w-32 gap-0.5 px-1 font-normal text-muted-foreground hover:text-foreground"
          >
            {live && <StatusDot tone={RUN_STATUS_TONE.running} />}
            <span className="truncate">{chosen?.name ?? t("runs.control.label")}</span>
            <ChevronDown aria-hidden />
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="end"
          className="max-w-80"
          onCloseAutoFocus={focusAfterRunMenu}
        >
          <DropdownMenuLabel className="truncate" title={context.worktree}>
            {where}
          </DropdownMenuLabel>
          <ConfigurationMenuItems context={context} />
        </DropdownMenuContent>
      </DropdownMenu>
    </span>
  );
}
