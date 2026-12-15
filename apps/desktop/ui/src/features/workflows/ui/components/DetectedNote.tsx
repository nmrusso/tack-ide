import { useTranslation } from "react-i18next";
import type { WorkflowPresetView } from "@/bindings";
import { Button } from "@/shared/ui/atoms/button";
import { Notice } from "@/shared/ui/molecules/notice";
import { openArtifactsSettings } from "../actions/openArtifactsSettings";

/** "Detected: <preset> · Change": the profile in effect is the convention recognized in the repository. */
export function DetectedNote({ projectId, preset }: { projectId: string; preset: WorkflowPresetView }) {
  const { t } = useTranslation();
  return (
    <Notice role="note" layout="inline" className="text-[11px]">
      <span>{t("workflows.detected.note", { preset: t(`workflows.presets.${preset}`) })}</span>
      <span aria-hidden>·</span>
      <Button
        variant="link"
        size="xs"
        className="h-auto px-0 text-[11px]"
        title={t("workflows.detected.changeHint")}
        onClick={() => {
          openArtifactsSettings(projectId);
        }}
      >
        {t("workflows.detected.change")}
      </Button>
    </Notice>
  );
}
