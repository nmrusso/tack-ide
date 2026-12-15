import { Languages } from "lucide-react";
import { useTranslation } from "react-i18next";
import { selectUiLanguage, useAppSettingsStore } from "@/features/settings/ui/stores/appSettingsStore";
import type { LanguagePreference } from "@/shared/i18n";
import { pickOption } from "@/shared/lib/list";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";

const CHOICES = ["system", "en", "es"] as const satisfies readonly LanguagePreference[];

/** Where the status bar's list opens: above it, at its end. */
const STATUS_BAR_CONTENT = { side: "top", align: "end", className: "w-auto" } as const;

/** `statusBar`: a compact picker with an icon, labelled by itself; `field`: a Settings form control (`id` from its field). */
type LanguageSelectProps = { variant: "statusBar" } | { variant: "field"; id: string };

/**
 * The interface language (system / English / Spanish): applied at once and saved as a general
 * setting. The status bar's picker and Settings → General both use it.
 */
export function LanguageSelect(props: LanguageSelectProps) {
  const { t } = useTranslation();
  const language = useAppSettingsStore(selectUiLanguage);
  const saveFailed = useAppSettingsStore((s) => (s.unsavedUiLanguage?.kind ?? null) !== null);
  const statusBar = props.variant === "statusBar";
  const label = t("settings.language.label");
  return (
    <Select
      value={language}
      onValueChange={(value) => {
        const choice = pickOption(CHOICES, value);
        if (choice) void useAppSettingsStore.getState().setUiLanguage(choice);
      }}
    >
      {props.variant === "statusBar" ? (
        <SelectTrigger
          size="xs"
          aria-label={label}
          title={saveFailed ? t("settings.language.saveFailed") : label}
          className="w-auto gap-1"
        >
          <Languages aria-hidden />
          <SelectValue />
        </SelectTrigger>
      ) : (
        <SelectTrigger id={props.id} size="sm" className="w-56">
          <SelectValue />
        </SelectTrigger>
      )}
      <SelectContent {...(statusBar ? STATUS_BAR_CONTENT : {})}>
        {CHOICES.map((choice) => (
          <SelectItem key={choice} value={choice}>
            {t(`settings.language.${choice}`)}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

/** The status bar's interface language picker. */
export function LanguagePicker() {
  return <LanguageSelect variant="statusBar" />;
}
