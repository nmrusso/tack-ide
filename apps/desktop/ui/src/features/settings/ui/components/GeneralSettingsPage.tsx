import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { GeneralSettings } from "@/features/settings/domain/types";
import { useFieldErrors } from "@/shared/hooks/useFieldErrors";
import { pickOption } from "@/shared/lib/list";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { FormField } from "@/shared/ui/molecules/form-field";
import { CommitInput } from "./CommitInput";
import { LanguageSelect } from "./LanguageSelect";
import { parseWholeNumber } from "../../domain/numberInput";
import { useSettingsSave } from "../hooks/useSettingsSave";

const WORKTREE_MODES = ["off", "create", "ask"] as const satisfies readonly GeneralSettings["defaultWorktreeMode"][];

type SecondsField = "lspIdleGraceSecs" | "stallToolAfterSecs" | "stallSilentAfterSecs";

function SecondsSetting({ field, label, hint, value }: { field: SecondsField; label: string; hint: string; value: number }) {
  const { t } = useTranslation();
  const save = useSettingsSave();
  const [error, setError] = useState<string | null>(null);
  return (
    <FormField label={label} hint={hint} error={error}>
      {({ id, describedBy }) => (
        <div className="flex items-center gap-2">
          <CommitInput
            id={id}
            describedBy={describedBy}
            value={String(value)}
            invalid={error !== null}
            inputMode="numeric"
            className="w-28"
            onResult={setError}
            onCommit={(text) => {
              const seconds = parseWholeNumber(text);
              if (seconds === null) return Promise.resolve(t("settings.fieldErrors.notANumber"));
              return save({ general: { [field]: seconds } });
            }}
          />
          <span className="text-xs text-muted-foreground">{t("settings.general.seconds")}</span>
        </div>
      )}
    </FormField>
  );
}

/** The Resources button's background total: off, or a refresh interval (presets, plus a stored value that is none). */
const RESOURCE_REFRESH_PRESETS = [0, 10, 30, 60, 300] as const;

function ResourceTotalRefreshSetting({ value }: { value: number }) {
  const { t } = useTranslation();
  const save = useSettingsSave();
  const [error, setError] = useState<string | null>(null);
  const choices: readonly number[] = RESOURCE_REFRESH_PRESETS.some((preset) => preset === value)
    ? RESOURCE_REFRESH_PRESETS
    : [...RESOURCE_REFRESH_PRESETS, value].sort((a, b) => a - b);
  const text = (secs: number) => {
    if (secs === 0) return t("resources.settings.off");
    if (secs % 60 === 0) return t("resources.settings.everyMinute", { count: secs / 60 });
    return t("resources.settings.every", { count: secs });
  };
  return (
    <FormField label={t("resources.settings.totalRefresh")} hint={t("resources.settings.totalRefreshHint")} error={error}>
      {({ id, describedBy }) => (
        <Select
          value={String(value)}
          onValueChange={(picked) => {
            const secs = pickOption(choices, picked);
            if (secs !== null) void save({ general: { resourceTotalRefreshSecs: secs } }).then(setError);
          }}
        >
          <SelectTrigger id={id} size="sm" aria-describedby={describedBy} className="w-56">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {choices.map((secs) => (
              <SelectItem key={secs} value={String(secs)}>
                {text(secs)}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      )}
    </FormField>
  );
}

/**
 * Settings → General: language, default shell, worktree mode for new projects, LSP and stall
 * times, and how often the Resources button's total is refreshed.
 */
export function GeneralSettingsPage({ general }: { general: GeneralSettings }) {
  const { t } = useTranslation();
  const save = useSettingsSave();
  const { errors, setError } = useFieldErrors<"shell" | "mode">();

  return (
    <div className="grid max-w-xl gap-5">
      <FormField label={t("settings.language.label")}>
        {({ id }) => <LanguageSelect variant="field" id={id} />}
      </FormField>

      <FormField label={t("settings.general.shell")} hint={t("settings.general.shellHint")} error={errors.shell}>
        {({ id, describedBy }) => (
          <CommitInput
            id={id}
            describedBy={describedBy}
            value={general.shell ?? ""}
            placeholder={t("settings.general.shellPlaceholder")}
            invalid={errors.shell !== undefined}
            className="font-mono"
            onResult={setError("shell")}
            // An empty shell goes back to the user's $SHELL.
            onCommit={(text) => save({ general: { shell: text.trim() } })}
          />
        )}
      </FormField>

      <FormField
        label={t("settings.general.worktreeMode")}
        hint={t("settings.general.worktreeModeHint")}
        error={errors.mode}
      >
        {({ id, describedBy }) => (
          <Select
            value={general.defaultWorktreeMode}
            onValueChange={(value) => {
              const mode = pickOption(WORKTREE_MODES, value);
              if (mode) void save({ general: { defaultWorktreeMode: mode } }).then(setError("mode"));
            }}
          >
            <SelectTrigger id={id} size="sm" aria-describedby={describedBy} className="w-56">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {WORKTREE_MODES.map((mode) => (
                <SelectItem key={mode} value={mode}>
                  {t(`projects.worktrees.settings.modes.${mode}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        )}
      </FormField>

      <SecondsSetting
        field="lspIdleGraceSecs"
        label={t("settings.general.lspIdleGrace")}
        hint={t("settings.general.lspIdleGraceHint")}
        value={general.lspIdleGraceSecs}
      />
      <SecondsSetting
        field="stallToolAfterSecs"
        label={t("settings.general.stallTool")}
        hint={t("settings.general.stallHint")}
        value={general.stallToolAfterSecs}
      />
      <SecondsSetting
        field="stallSilentAfterSecs"
        label={t("settings.general.stallSilent")}
        hint={t("settings.general.stallHint")}
        value={general.stallSilentAfterSecs}
      />
      <ResourceTotalRefreshSetting value={general.resourceTotalRefreshSecs} />
    </div>
  );
}
