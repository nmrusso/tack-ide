import { CircleOff, Database, FileCode2, FileQuestion, ScanSearch, SquarePen } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { WorkflowSetupView_Serialize } from "@/bindings";
import { Button } from "@/shared/ui/atoms/button";
import { Alert } from "@/shared/ui/molecules/alert";

const ICONS = {
  detected: ScanSearch,
  app: Database,
  repo: FileCode2,
  off: CircleOff,
  none: FileQuestion,
} as const;

interface WorkflowSourceBannerProps {
  setup: WorkflowSetupView_Serialize;
  /** The repository file as shown (relative to the project when inside it). */
  repoPath: string;
  onEditFile: () => void;
}

/** Where the profile in effect comes from: detected, stored in the app, the repository's file, off or none. */
export function WorkflowSourceBanner({ setup, repoPath, onEditFile }: WorkflowSourceBannerProps) {
  const { t } = useTranslation();
  const { source, preset, problem } = setup;
  const presetName = preset === null ? null : t(`workflows.presets.${preset}`);
  const Icon = ICONS[source];

  let title: string;
  let hint: string;
  switch (source) {
    case "detected":
      title = t("workflows.setup.source.detected", { preset: presetName ?? "" });
      hint = t("workflows.setup.source.detectedHint");
      break;
    case "app":
      title =
        presetName === null ? t("workflows.setup.source.app") : t("workflows.setup.source.appPreset", { preset: presetName });
      hint = t("workflows.setup.source.appHint");
      break;
    case "repo":
      title = t("workflows.setup.source.repo");
      hint = t("workflows.setup.source.repoHint", { path: repoPath });
      break;
    case "off":
      title = t("workflows.setup.source.off");
      hint = t("workflows.setup.source.offHint");
      break;
    case "none":
      title = t("workflows.setup.source.none");
      hint = t("workflows.setup.source.noneHint");
      break;
  }

  return (
    <div className="flex flex-col gap-2">
      <div
        role="status"
        aria-label={t("workflows.setup.source.label")}
        data-source={source}
        className="flex items-start gap-3 rounded-md border border-border bg-muted/40 px-3 py-2"
      >
        <Icon aria-hidden className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <strong className="text-sm font-semibold">{title}</strong>
          <span className="text-xs break-words text-muted-foreground">{hint}</span>
        </div>
        {source === "repo" && (
          <Button type="button" variant="outline" size="sm" onClick={onEditFile}>
            <SquarePen aria-hidden />
            {t("workflows.setup.editFile")}
          </Button>
        )}
      </div>
      {problem !== null && <Alert>{t("workflows.setup.source.problem", { problem })}</Alert>}
    </div>
  );
}
