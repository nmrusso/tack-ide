import { useTranslation } from "react-i18next";
import { COMPACT_TABS_OPTIONS, INTERFACE_SIZES, THEMES, useAppearanceStore, useInterfaceSizeStore } from "@/features/layout";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { FormField } from "@/shared/ui/molecules/form-field";

interface AppearanceSelectProps<T extends string | number> {
  label: string;
  hint: string;
  value: T;
  options: readonly T[];
  nameOf: (option: T) => string;
  onChoose: (option: T) => void;
}

/** One Appearance preference: a list of its options, applied as soon as one is chosen. */
function AppearanceSelect<T extends string | number>({ label, hint, value, options, nameOf, onChoose }: AppearanceSelectProps<T>) {
  return (
    <FormField label={label} hint={hint}>
      {({ id, describedBy }) => (
        <Select
          value={String(value)}
          onValueChange={(chosen) => {
            const option = options.find((candidate) => String(candidate) === chosen);
            if (option !== undefined) onChoose(option);
          }}
        >
          <SelectTrigger id={id} size="sm" aria-describedby={describedBy} className="w-64">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {options.map((option) => (
              <SelectItem key={option} value={String(option)}>
                {nameOf(option)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    </FormField>
  );
}

const SIZE_OPTIONS = ["auto", ...INTERFACE_SIZES] as const;

/**
 * Settings → Appearance: how the UI looks on this machine (kept in its local storage, applied at
 * once). Theme: dark, light or the OS's. Interface size: the zoom of the whole window, automatic (by its monitor) or chosen. Compact
 * panel tabs: the side panel's tabs (and other crowded tab strips) as icons only — always, never, or
 * when their names do not fit.
 */
export function AppearanceSettingsPage() {
  const { t } = useTranslation();
  const theme = useAppearanceStore((s) => s.theme);
  const size = useAppearanceStore((s) => s.interfaceSize);
  const compact = useAppearanceStore((s) => s.compactPanelTabs);
  const automatic = useInterfaceSizeStore((s) => s.automatic);
  return (
    <div className="grid max-w-xl gap-5">
      <AppearanceSelect
        label={t("settings.appearance.theme")}
        hint={t("settings.appearance.themeHint")}
        value={theme}
        options={THEMES}
        nameOf={(option) => t(`settings.appearance.themes.${option}`)}
        onChoose={useAppearanceStore.getState().setTheme}
      />
      <AppearanceSelect
        label={t("settings.appearance.interfaceSize")}
        hint={t("settings.appearance.interfaceSizeHint")}
        value={size}
        options={SIZE_OPTIONS}
        nameOf={(option) =>
          option === "auto"
            ? t("settings.appearance.interfaceSizeAuto", { percent: automatic })
            : t("settings.appearance.interfaceSizePercent", { percent: option })
        }
        onChoose={useAppearanceStore.getState().setInterfaceSize}
      />
      <AppearanceSelect
        label={t("settings.appearance.compactTabs")}
        hint={t("settings.appearance.compactTabsHint")}
        value={compact}
        options={COMPACT_TABS_OPTIONS}
        nameOf={(option) => t(`settings.appearance.compact.${option}`)}
        onChoose={useAppearanceStore.getState().setCompactPanelTabs}
      />
    </div>
  );
}
