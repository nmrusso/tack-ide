import { useTranslation } from "react-i18next";
import type { PaneHeaderProps } from "@/features/layout";
import { runOfPanel } from "@/features/runs/domain/runIds";
import type { PreviewPanelParams, RunPanelParams } from "@/features/runs/ui/actions/runPanels";
import { PreviewPaneTitle, RunPaneTitle } from "./PaneTitles";

/** A run pane's header: its status dot, configuration and worktree; closing it leaves the run running. */
export function RunHeader({ panelId, Frame }: PaneHeaderProps<RunPanelParams>) {
  const { t } = useTranslation();
  return <Frame title={<RunPaneTitle runId={runOfPanel(panelId)} />} closeLabel={t("runs.pane.close")} />;
}

/** The preview pane's header: the run it shows. */
export function PreviewHeader({ params, Frame }: PaneHeaderProps<PreviewPanelParams>) {
  const { t } = useTranslation();
  return <Frame title={<PreviewPaneTitle projectId={params.projectId} />} closeName={t("runs.preview.label")} />;
}
