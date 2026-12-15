import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { SettingsPatch } from "@/features/settings/domain/types";
import { useAppSettingsStore } from "@/features/settings/ui/stores/appSettingsStore";
import { settingsErrorText } from "../../domain/settingsErrorText";

/** Saves a partial change; resolves to why it was refused (translated), or `null` once saved. */
export function useSettingsSave(): (patch: SettingsPatch) => Promise<string | null> {
  const { t } = useTranslation();
  return useCallback(
    async (patch) => {
      const failure = await useAppSettingsStore.getState().update(patch);
      return failure ? settingsErrorText(t, failure) : null;
    },
    [t],
  );
}
