import { useTranslation } from "react-i18next";
import { useRightPanelStore } from "@/features/layout";
import { Button } from "@/shared/ui/atoms/button";

/** "Start with the default side panel": forgets the arrangement saved for the project, then draws again. */
export function StartOverButton({ size, onRetry }: { size: "xs" | "sm"; onRetry: () => void }) {
  const { t } = useTranslation();
  return (
    <Button
      size={size}
      variant="outline"
      onClick={() => {
        useRightPanelStore.getState().startOver();
        onRetry();
      }}
    >
      {t("app.failed.startOver")}
    </Button>
  );
}
