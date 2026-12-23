import { Gauge } from "lucide-react";
import { useTranslation } from "react-i18next";
import { PartBoundary } from "@/features/layout";
import { useResourcesStore } from "@/features/resources/ui/stores/resourcesStore";
import { focusActiveSession } from "@/features/sessions";
import { useAppSettingsStore } from "@/features/settings";
import { cn } from "@/shared/lib/utils";
import { shortcutTitle, useShortcutHandler, useShortcutHint } from "@/shared/shortcuts";
import { Popover, PopoverContent, PopoverTrigger } from "@/shared/ui/atoms/popover";
import { ResourcePanel } from "./ResourcePanel";
import { useCpuCores } from "../hooks/useCpuCores";
import { cpuLevel, formatMemory, formatCpu, levelClass, totalMemoryLevel, worse } from "../../domain/usageFormat";

/**
 * The Resources button (sessions header): the app's total CPU (a share of the whole machine; the
 * label says how many cores that is) and memory, refreshed in the
 * background at Settings → General's interval (just the icon when that is off); a click, or its
 * shortcut, opens the popover with a row per session.
 */
export function ResourceButton() {
  const { t, i18n } = useTranslation();
  const isOpen = useResourcesStore((s) => s.isOpen);
  const totals = useResourcesStore((s) => s.totals);
  const cores = useCpuCores();
  const totalOn = useAppSettingsStore((s) => (s.settings?.general.resourceTotalRefreshSecs ?? 0) > 0);
  const keys = useShortcutHint("resources.open");
  useShortcutHandler("resources.open", () => {
    useResourcesStore.getState().toggle();
  });

  const shown = totalOn && totals !== null ? totals : null;
  const cpu = shown ? formatCpu(shown.cpuPercent, i18n.language) : "";
  const memory = shown ? formatMemory(shown.memoryBytes, i18n.language) : "";
  const label = shown
    ? shown.cpuPercent === null
      ? t("resources.button.withTotalNoCpu", { cpu, memory })
      : t("resources.button.withTotal", { cpu, cores: cores(shown.cpuPercent) ?? "", memory })
    : t("resources.button.label");
  const level = shown ? worse(cpuLevel(shown.cpuPercent), totalMemoryLevel(shown.memoryBytes)) : "normal";

  return (
    <Popover
      open={isOpen}
      onOpenChange={(open) => {
        const store = useResourcesStore.getState();
        if (open) store.open();
        else store.close();
      }}
    >
      <PopoverTrigger asChild>
        <button
          type="button"
          aria-label={label}
          title={shortcutTitle(t, label, keys)}
          className={cn(
            "inline-flex h-6 max-w-full min-w-0 items-center gap-1 rounded-md px-1.5 text-[11px] text-muted-foreground tabular-nums hover:bg-accent hover:text-foreground",
            isOpen && "bg-accent text-foreground",
            levelClass(level),
          )}
        >
          <Gauge aria-hidden className="size-3.5 shrink-0" />
          {shown && <span className="truncate">{t("resources.button.total", { cpu, memory })}</span>}
        </button>
      </PopoverTrigger>
      <PopoverContent
        align="start"
        className="w-[36rem] max-w-[calc(100vw-2rem)] p-0"
        aria-label={t("resources.popover.title")}
        onCloseAutoFocus={(event) => {
          // Back to the terminal (a row's click already went to its session).
          event.preventDefault();
          focusActiveSession();
        }}
      >
        <PartBoundary part="panel">
          <ResourcePanel />
        </PartBoundary>
      </PopoverContent>
    </Popover>
  );
}
