import { ArrowDown, ChevronDown, ChevronRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import { rowKey, sortedRows, type ResourceSort } from "@/features/resources/domain/resourceRows";
import type { ResourceRow } from "@/features/resources/domain/types";
import { useResourcesStore } from "@/features/resources/ui/stores/resourcesStore";
import { activateSession } from "@/features/sessions";
import { cn } from "@/shared/lib/utils";
import { Sparkline } from "@/shared/ui/atoms/sparkline";
import { useCpuCores } from "../hooks/useCpuCores";
import { cpuLevel, formatMemory, formatCpu, levelClass, memoryLevel, totalMemoryLevel } from "../../domain/usageFormat";

/**
 * The share of the machine a row's CPU line reaches the top at, unless it peaks higher (`cpuLevel`'s
 * high): a quarter of the machine, where CPU turns high.
 */
const CPU_LINE_SCALE_PERCENT = 25;

/** The name a row shows: the session's, its terminal's, or the app's. */
function useRowName(): (row: ResourceRow) => string {
  const { t } = useTranslation();
  return (row) => {
    if (row.kind === "app") return t("resources.rows.app");
    if (row.kind === "terminal") {
      return row.name ? t("resources.rows.terminalOf", { session: row.name }) : t("resources.rows.terminal");
    }
    return row.name;
  };
}

function SortHeader({ sort, label }: { sort: ResourceSort; label: string }) {
  const { t } = useTranslation();
  const current = useResourcesStore((s) => s.sort);
  const active = current === sort;
  return (
    <th scope="col" className="px-2 py-1.5 text-right font-medium" aria-sort={active ? "descending" : "none"}>
      <button
        type="button"
        className={cn("inline-flex items-center gap-1 hover:text-foreground", active && "text-foreground")}
        title={active ? t("resources.sortedBy", { column: label }) : t("resources.sortBy", { column: label })}
        onClick={() => {
          useResourcesStore.getState().setSort(sort);
        }}
      >
        {label}
        <ArrowDown aria-hidden className={cn("size-3", !active && "invisible")} />
      </button>
    </th>
  );
}

function TopProcesses({ row, name, colSpan }: { row: ResourceRow; name: string; colSpan: number }) {
  const { t, i18n } = useTranslation();
  const cores = useCpuCores();
  return (
    <tr className="bg-muted/30">
      <td colSpan={colSpan} className="px-2 pb-2 pl-8">
        {row.top.length === 0 ? (
          <p className="text-muted-foreground">{t("resources.rows.noProcesses")}</p>
        ) : (
          <ul aria-label={t("resources.rows.topLabel", { name })} className="grid gap-0.5">
            {row.top.map((process) => (
              <li key={process.pid} className="grid grid-cols-[minmax(0,1fr)_4.5rem_4rem_5rem] gap-2 font-mono">
                <span className="truncate">{process.name}</span>
                <span className="text-muted-foreground">{t("resources.rows.pid", { pid: process.pid })}</span>
                <span
                  className={cn("text-right tabular-nums", levelClass(cpuLevel(process.cpuPercent)))}
                  title={cores(process.cpuPercent)}
                >
                  {formatCpu(process.cpuPercent, i18n.language)}
                </span>
                <span className={cn("text-right tabular-nums", levelClass(memoryLevel(process.memoryBytes)))}>
                  {formatMemory(process.memoryBytes, i18n.language)}
                </span>
              </li>
            ))}
          </ul>
        )}
      </td>
    </tr>
  );
}

function UsageRowView({ row }: { row: ResourceRow }) {
  const { t, i18n } = useTranslation();
  const cores = useCpuCores();
  const key = rowKey(row);
  const name = useRowName()(row);
  const expanded = useResourcesStore((s) => s.expanded[key] === true);
  const history = useResourcesStore((s) => s.history[key]);
  const sessionId = row.kind === "app" ? null : (row.sessionId ?? null);
  const notRunning = row.kind === "session" && row.processCount === 0;
  const focus = () => {
    if (!sessionId) return;
    useResourcesStore.getState().close();
    activateSession(sessionId);
  };
  return (
    <>
      <tr
        data-row={key}
        className={cn("border-t border-border/60", sessionId && "cursor-pointer hover:bg-accent/50")}
        onClick={focus}
      >
        <td className="w-6 pl-1">
          <button
            type="button"
            aria-expanded={expanded}
            aria-label={t(expanded ? "resources.rows.hideTop" : "resources.rows.showTop", { name })}
            className="inline-flex size-5 items-center justify-center rounded-sm text-muted-foreground hover:text-foreground"
            onClick={(event) => {
              event.stopPropagation();
              useResourcesStore.getState().toggleExpanded(key);
            }}
          >
            {expanded ? <ChevronDown aria-hidden className="size-3.5" /> : <ChevronRight aria-hidden className="size-3.5" />}
          </button>
        </td>
        <th scope="row" className="max-w-0 py-1.5 pr-2 text-left font-normal">
          {sessionId ? (
            <button
              type="button"
              className="block max-w-full truncate text-left hover:underline"
              title={t("resources.rows.goTo", { name })}
              onClick={(event) => {
                event.stopPropagation();
                focus();
              }}
            >
              {name}
            </button>
          ) : (
            <span className="block truncate" title={t("resources.rows.appHint")}>
              {name}
            </span>
          )}
          <span className="block truncate text-[11px] text-muted-foreground">
            {notRunning ? t("resources.rows.notRunning") : (row.projectName ?? (row.kind === "app" ? t("resources.rows.appHint") : ""))}
          </span>
        </th>
        <td className={cn("px-2 text-right tabular-nums", levelClass(cpuLevel(row.cpuPercent)))} title={cores(row.cpuPercent)}>
          {formatCpu(row.cpuPercent, i18n.language)}
        </td>
        <td className={cn("px-2 text-right tabular-nums", levelClass(memoryLevel(row.memoryBytes)))}>
          {formatMemory(row.memoryBytes, i18n.language)}
        </td>
        <td className="px-2 text-right text-muted-foreground tabular-nums">{row.processCount}</td>
        <td className={cn("px-2 text-muted-foreground", levelClass(cpuLevel(row.cpuPercent)))}>
          <Sparkline points={history ?? []} scale={CPU_LINE_SCALE_PERCENT} />
        </td>
      </tr>
      {expanded && <TopProcesses row={row} name={name} colSpan={6} />}
    </>
  );
}

/**
 * The popover's content: a row per session (then the terminals no session runs in, then the app)
 * with its CPU (a share of the whole machine; its tooltip says how many cores), memory, process
 * count and CPU since the popover opened; sortable by CPU or
 * memory, each row expandable to its busiest processes; a session's row goes to the session.
 */
export function ResourcePanel() {
  const { t, i18n } = useTranslation();
  const rows = useResourcesStore((s) => s.rows);
  const sort = useResourcesStore((s) => s.sort);
  const totals = useResourcesStore((s) => s.totals);
  const cpuCount = useResourcesStore((s) => s.cpuCount);
  const cores = useCpuCores();
  return (
    <div className="grid gap-2 text-xs">
      <div className="px-3 pt-3">
        <h2 className="text-sm font-semibold">{t("resources.popover.title")}</h2>
        <p className="text-muted-foreground">{t("resources.popover.description")}</p>
      </div>
      {rows === null ? (
        <p role="status" className="px-3 pb-3 text-muted-foreground">
          {t("resources.popover.measuring")}
        </p>
      ) : (
        <table className="w-full table-fixed border-collapse">
          <colgroup>
            <col className="w-7" />
            <col />
            <col className="w-16" />
            <col className="w-20" />
            <col className="w-20" />
            <col className="w-20" />
          </colgroup>
          <thead className="text-muted-foreground">
            <tr>
              <td />
              <th scope="col" className="py-1.5 pr-2 text-left font-medium">
                {t("resources.columns.name")}
              </th>
              <SortHeader sort="cpu" label={t("resources.columns.cpu")} />
              <SortHeader sort="memory" label={t("resources.columns.memory")} />
              <th scope="col" className="px-2 py-1.5 text-right font-medium">
                {t("resources.columns.processes")}
              </th>
              <th scope="col" className="px-2 py-1.5 text-left font-medium">
                {t("resources.columns.trend")}
              </th>
            </tr>
          </thead>
          <tbody>
            {sortedRows(rows, sort).map((row) => (
              <UsageRowView key={rowKey(row)} row={row} />
            ))}
          </tbody>
          {totals && (
            <tfoot className="border-t border-border font-medium">
              <tr>
                <td />
                <th scope="row" className="py-1.5 pr-2 text-left">
                  {t("resources.popover.total")}
                </th>
                <td
                  className={cn("px-2 text-right tabular-nums", levelClass(cpuLevel(totals.cpuPercent)))}
                  title={cores(totals.cpuPercent)}
                >
                  {formatCpu(totals.cpuPercent, i18n.language)}
                </td>
                <td className={cn("px-2 text-right tabular-nums", levelClass(totalMemoryLevel(totals.memoryBytes)))}>
                  {formatMemory(totals.memoryBytes, i18n.language)}
                </td>
                <td className="px-2 text-right tabular-nums">{totals.processCount}</td>
                <td />
              </tr>
            </tfoot>
          )}
        </table>
      )}
      <p className="border-t border-border px-3 py-2 text-[11px] text-muted-foreground">
        {t("resources.popover.cpuNote", { count: cpuCount })} {t("resources.popover.memoryNote")}
      </p>
    </div>
  );
}
