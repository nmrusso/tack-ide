import { Settings } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useSettingsDialogStore } from "@/features/settings/ui/stores/settingsDialogStore";
import { useShortcutHint } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";

/** Opens Settings from the status bar; its tooltip shows the effective shortcut. */
export function SettingsButton() {
  const { t } = useTranslation();
  const keys = useShortcutHint("settings.open");
  const label = t("settings.openButton");
  return (
    <Button
      type="button"
      variant="ghost"
      size="icon-xs"
      aria-label={label}
      title={keys ? `${label} (${keys})` : label}
      onClick={() => {
        useSettingsDialogStore.getState().show();
      }}
      className="size-5"
    >
      <Settings aria-hidden />
    </Button>
  );
}
