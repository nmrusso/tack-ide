import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { ModelSelect } from "@/features/providers";
import type { AppSettings } from "@/features/settings/domain/types";
import { useFieldErrors } from "@/shared/hooks/useFieldErrors";
import { formatShortcut } from "@/shared/shortcuts";
import { Checkbox } from "@/shared/ui/atoms/checkbox";
import { Label } from "@/shared/ui/atoms/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { FormField } from "@/shared/ui/molecules/form-field";
import { CommitInput } from "./CommitInput";
import { parseWholeNumber } from "../../domain/numberInput";
import { useSettingsSave } from "../hooks/useSettingsSave";

type AssistantSettings = AppSettings["assistant"];

const PROVIDERS = ["claude", "codex"] as const satisfies readonly AssistantSettings["provider"][];

type Field = "provider" | "loadProjectContext" | "timeoutSecs";

function ModelSetting({
  provider,
  label,
  hint,
  value,
}: {
  provider: AssistantSettings["provider"];
  label: string;
  hint: string;
  value: string | null;
}) {
  const save = useSettingsSave();
  const [error, setError] = useState<string | null>(null);
  // Empty goes back to the CLI's own default.
  const saveModel = (model: string) => save({ assistant: { [`${provider}Model`]: model } });
  return (
    <FormField label={label} hint={hint} error={error}>
      {({ id, describedBy }) => (
        <ModelSelect
          id={id}
          describedBy={describedBy}
          provider={provider}
          value={value}
          onChange={(model) => {
            void saveModel(model ?? "").then(setError);
          }}
          size="sm"
          className="w-64"
          renderOther={({ label: otherLabel, placeholder, close }) => (
            <CommitInput
              label={otherLabel}
              describedBy={describedBy}
              value={value ?? ""}
              placeholder={placeholder}
              invalid={error !== null}
              className="w-64 font-mono"
              onResult={(refused) => {
                setError(refused);
                if (refused === null) close();
              }}
              onCommit={(text) => saveModel(text.trim())}
            />
          )}
        />
      )}
    </FormField>
  );
}

/**
 * Settings → Assistant: the CLI the editor's code assistant runs on, each CLI's model (from a list;
 * Default: its own), whether the worktree's instructions and skills load, and the timeout.
 */
export function AssistantSettingsPage({ assistant }: { assistant: AssistantSettings }) {
  const { t } = useTranslation();
  const save = useSettingsSave();
  const contextId = useId();
  const { errors, setError } = useFieldErrors<Field>();

  return (
    <div className="grid max-w-xl gap-5">
      <p className="text-sm text-muted-foreground">
        {t("settings.assistant.description", { keys: formatShortcut("assist.open") })}
      </p>

      <FormField label={t("settings.assistant.provider")} error={errors.provider}>
        {({ id, describedBy }) => (
          <Select
            value={assistant.provider}
            onValueChange={(value) => {
              const provider = PROVIDERS.find((candidate) => candidate === value);
              if (provider) void save({ assistant: { provider } }).then(setError("provider"));
            }}
          >
            <SelectTrigger id={id} size="sm" aria-describedby={describedBy} className="w-56">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {PROVIDERS.map((provider) => (
                <SelectItem key={provider} value={provider}>
                  {t(`providers.cliNames.${provider}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        )}
      </FormField>

      <ModelSetting
        provider="claude"
        label={t("settings.assistant.claudeModel")}
        hint={t("settings.assistant.claudeModelHint")}
        value={assistant.claudeModel}
      />
      <ModelSetting
        provider="codex"
        label={t("settings.assistant.codexModel")}
        hint={t("settings.assistant.codexModelHint")}
        value={assistant.codexModel}
      />

      <div className="grid gap-1.5">
        <div className="flex items-center gap-2">
          <Checkbox
            id={contextId}
            checked={assistant.loadProjectContext}
            aria-describedby={`${contextId}-hint`}
            onCheckedChange={(checked) => {
              void save({ assistant: { loadProjectContext: checked === true } }).then(setError("loadProjectContext"));
            }}
          />
          <Label htmlFor={contextId}>{t("settings.assistant.loadProjectContext")}</Label>
        </div>
        <p id={`${contextId}-hint`} className="text-xs text-muted-foreground">
          {t("settings.assistant.loadProjectContextHint")}
        </p>
        {errors.loadProjectContext && (
          <p role="alert" className="text-xs text-destructive">
            {errors.loadProjectContext}
          </p>
        )}
      </div>

      <FormField label={t("settings.assistant.timeout")} hint={t("settings.assistant.timeoutHint")} error={errors.timeoutSecs}>
        {({ id, describedBy }) => (
          <div className="flex items-center gap-2">
            <CommitInput
              id={id}
              describedBy={describedBy}
              value={String(assistant.timeoutSecs)}
              invalid={errors.timeoutSecs !== undefined}
              inputMode="numeric"
              className="w-28"
              onResult={setError("timeoutSecs")}
              onCommit={(text) => {
                const seconds = parseWholeNumber(text);
                if (seconds === null) return Promise.resolve(t("settings.fieldErrors.notANumber"));
                return save({ assistant: { timeoutSecs: seconds } });
              }}
            />
            <span className="text-xs text-muted-foreground">{t("settings.assistant.seconds")}</span>
          </div>
        )}
      </FormField>
    </div>
  );
}
