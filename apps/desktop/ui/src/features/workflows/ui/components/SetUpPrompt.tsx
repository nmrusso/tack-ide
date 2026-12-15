import { Settings2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/shared/ui/atoms/button";
import { useArtifactsStore } from "@/features/workflows/ui/stores/artifactsStore";
import { openArtifactsSettings } from "../actions/openArtifactsSettings";

/** No profile in effect: none set up (offer to set one up) or Off (say so, offer to change it). */
export function SetUpPrompt({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const off = useArtifactsStore((s) => s.workflow?.source === "off");

  if (off) {
    return (
      <p className="flex flex-wrap items-center gap-x-1 text-xs text-muted-foreground">
        <span>{t("workflows.noProfile.off")}</span>
        <Button
          variant="link"
          size="xs"
          className="h-auto px-0"
          onClick={() => {
            openArtifactsSettings(projectId);
          }}
        >
          {t("workflows.noProfile.change")}
        </Button>
      </p>
    );
  }

  return (
    <div className="flex flex-col gap-2 text-xs">
      <h3 className="text-sm font-semibold">{t("workflows.noProfile.title")}</h3>
      <p className="text-muted-foreground">{t("workflows.noProfile.body")}</p>
      <Button
        variant="outline"
        size="sm"
        className="self-start"
        onClick={() => {
          openArtifactsSettings(projectId);
        }}
      >
        <Settings2 aria-hidden />
        {t("workflows.noProfile.setUp")}
      </Button>
    </div>
  );
}
