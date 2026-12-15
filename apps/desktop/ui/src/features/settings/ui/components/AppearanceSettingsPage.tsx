import { useTranslation } from "react-i18next";
import { COMPACT_TABS_OPTIONS, useAppearanceStore } from "@/features/layout";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { FormField } from "@/shared/ui/molecules/form-field";

/**
 * Settings → Appearance: how the UI looks on this machine (kept in its local storage, applied at
 * once). Compact panel tabs: the side panel's tabs (and other crowded tab strips) as icons only —
 * always, never, or when their names do not fit.
 */
export function AppearanceSettingsPage() {
  const { t } = useTranslation();
  const compact = useAppearanceStore((s) => s.compactPanelTabs);
  return (
    <div className="grid max-w-xl gap-5">
      <FormField label={t("settings.appearance.compactTabs")} hint={t("settings.appearance.compactTabsHint")}>
        {({ id, describedBy }) => (
          <Select
            value={compact}
            onValueChange={(value) => {
              const option = COMPACT_TABS_OPTIONS.find((candidate) => candidate === value);
              if (option) useAppearanceStore.getState().setCompactPanelTabs(option);
            }}
          >
            <SelectTrigger id={id} size="sm" aria-describedby={describedBy} className="w-56">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {COMPACT_TABS_OPTIONS.map((option) => (
                <SelectItem key={option} value={option}>
                  {t(`settings.appearance.compact.${option}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        )}
      </FormField>
    </div>
  );
}
