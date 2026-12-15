import { TriangleAlert } from "lucide-react";
import { useId, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { ModelSelect } from "@/features/providers";
import { cn } from "@/shared/lib/utils";
import { Checkbox } from "@/shared/ui/atoms/checkbox";
import { Input } from "@/shared/ui/atoms/input";
import { Label } from "@/shared/ui/atoms/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import {
  CLAUDE_EFFORTS,
  CLAUDE_PERMISSION_MODES,
  CODEX_APPROVALS,
  CODEX_SANDBOXES,
  codexDanger,
  dangerousExtraArgs,
  isDangerousPermissionMode,
  isDangerousSandbox,
  parseExtraArgs,
  reservedLaunchArgument,
  type ClaudeLaunchOptions,
  type CodexLaunchOptions,
} from "../../domain/launchOptions";
import type { LaunchOptions } from "../../domain/types";

/** The select value meaning "not passed" (Radix selects cannot hold an empty value). */
const UNSET = "__default";

const DANGER = "border-destructive text-destructive";

/** A short red line under a dangerous choice. */
function DangerWarning({ id, children }: { id: string; children: ReactNode }) {
  return (
    <p id={id} className="flex items-start gap-1.5 text-xs text-destructive">
      <TriangleAlert aria-hidden className="mt-px size-3.5 shrink-0" />
      {children}
    </p>
  );
}

/** The warning line for a dangerous launch (chosen or typed among the extras), `null` for a safe one. */
function dangerWarningKey(options: LaunchOptions) {
  if (options.provider === "claude") {
    return isDangerousPermissionMode(options.permissionMode) || dangerousExtraArgs(options)
      ? "sessions.dialog.launch.claude.dangerWarning"
      : null;
  }
  switch (codexDanger(options)) {
    case "bypass":
      return "sessions.dialog.launch.codex.bypassWarning";
    case "noSandbox":
      return "sessions.dialog.launch.codex.sandboxWarning";
    case null:
      return null;
  }
}

/** A labelled select of the dialog. */
function Choice({
  label,
  value,
  onChange,
  options,
  dangerous = () => false,
  disabled,
  describedBy,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: readonly { value: string; label: string }[];
  dangerous?: (value: string) => boolean;
  disabled?: boolean;
  describedBy?: string | undefined;
}) {
  const id = useId();
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      <Select value={value} onValueChange={onChange} disabled={disabled ?? false}>
        <SelectTrigger
          id={id}
          aria-describedby={describedBy}
          data-dangerous={dangerous(value) || undefined}
          className={cn("w-full", dangerous(value) && DANGER)}
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {options.map((option) => (
            <SelectItem
              key={option.value}
              value={option.value}
              className={cn(dangerous(option.value) && "text-destructive focus:text-destructive")}
            >
              {option.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}

function ModelField({
  provider,
  value,
  onChange,
}: {
  provider: LaunchOptions["provider"];
  value: string | null | undefined;
  onChange: (model: string | null) => void;
}) {
  const { t } = useTranslation();
  const id = useId();
  return (
    <div className="grid gap-1.5">
      <Label htmlFor={id}>{t("sessions.dialog.launch.model")}</Label>
      <ModelSelect
        id={id}
        provider={provider}
        value={value ?? null}
        onChange={onChange}
        renderOther={({ label, placeholder }) => (
          <Input
            aria-label={label}
            value={value ?? ""}
            placeholder={placeholder}
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => {
              onChange(event.target.value === "" ? null : event.target.value);
            }}
          />
        )}
      />
    </div>
  );
}

interface ProviderFieldsProps<Options> {
  options: Options;
  onChange: (next: LaunchOptions) => void;
  /** The id of the danger warning line (rendered by `LaunchOptionsFields`). */
  warningId: string;
}

function ClaudeFields({ options, onChange, warningId }: ProviderFieldsProps<ClaudeLaunchOptions>) {
  const { t } = useTranslation();
  const dangerous = isDangerousPermissionMode(options.permissionMode);
  return (
    <>
      <div className="grid grid-cols-2 gap-3">
        <Choice
          label={t("sessions.dialog.launch.claude.permissionMode")}
          value={options.permissionMode}
          onChange={(value) => {
            const mode = CLAUDE_PERMISSION_MODES.find((m) => m === value);
            if (mode) onChange({ ...options, permissionMode: mode });
          }}
          options={CLAUDE_PERMISSION_MODES.map((mode) => ({
            value: mode,
            label: t(`sessions.dialog.launch.claude.modes.${mode}`),
          }))}
          dangerous={(value) => value === "bypassPermissions"}
          describedBy={dangerous ? warningId : undefined}
        />
        <Choice
          label={t("sessions.dialog.launch.claude.effort")}
          value={options.effort ?? UNSET}
          onChange={(value) => {
            onChange({ ...options, effort: CLAUDE_EFFORTS.find((e) => e === value) ?? null });
          }}
          options={[
            { value: UNSET, label: t("sessions.dialog.launch.default") },
            ...CLAUDE_EFFORTS.map((effort) => ({
              value: effort,
              label: t(`sessions.dialog.launch.claude.efforts.${effort}`),
            })),
          ]}
        />
      </div>
      <ModelField
        provider={options.provider}
        value={options.model}
        onChange={(model) => {
          onChange({ ...options, model });
        }}
      />
    </>
  );
}

function CodexFields({ options, onChange, warningId }: ProviderFieldsProps<CodexLaunchOptions>) {
  const { t } = useTranslation();
  const bypassId = useId();
  const bypass = options.bypassApprovalsAndSandbox;
  const noSandbox = !bypass && isDangerousSandbox(options.sandbox);
  return (
    <>
      <div className="grid grid-cols-2 gap-3">
        <Choice
          label={t("sessions.dialog.launch.codex.sandbox")}
          value={options.sandbox ?? UNSET}
          onChange={(value) => {
            onChange({ ...options, sandbox: CODEX_SANDBOXES.find((s) => s === value) ?? null });
          }}
          options={[
            { value: UNSET, label: t("sessions.dialog.launch.default") },
            ...CODEX_SANDBOXES.map((sandbox) => ({
              value: sandbox,
              label: t(`sessions.dialog.launch.codex.sandboxes.${sandbox}`),
            })),
          ]}
          dangerous={(value) => value === "danger-full-access"}
          disabled={bypass}
          describedBy={noSandbox ? warningId : undefined}
        />
        <Choice
          label={t("sessions.dialog.launch.codex.approval")}
          value={options.approval ?? UNSET}
          onChange={(value) => {
            onChange({ ...options, approval: CODEX_APPROVALS.find((a) => a === value) ?? null });
          }}
          options={[
            { value: UNSET, label: t("sessions.dialog.launch.default") },
            ...CODEX_APPROVALS.map((approval) => ({
              value: approval,
              label: t(`sessions.dialog.launch.codex.approvals.${approval}`),
            })),
          ]}
          disabled={bypass}
        />
      </div>
      <ModelField
        provider={options.provider}
        value={options.model}
        onChange={(model) => {
          onChange({ ...options, model });
        }}
      />
      <div className="flex items-center gap-2">
        <Checkbox
          id={bypassId}
          checked={bypass}
          aria-describedby={bypass ? warningId : undefined}
          className={cn(
            bypass &&
              "border-destructive data-[state=checked]:border-destructive data-[state=checked]:bg-destructive data-[state=checked]:text-white dark:data-[state=checked]:bg-destructive",
          )}
          onCheckedChange={(checked) => {
            onChange({ ...options, bypassApprovalsAndSandbox: checked === true });
          }}
        />
        <Label htmlFor={bypassId} className="text-destructive">
          {t("sessions.dialog.launch.codex.bypass")}
        </Label>
      </div>
    </>
  );
}

/** "Advanced": extra CLI arguments, one per line (each one a separate argument, never a shell line). */
function ExtraArgsField({
  options,
  onChange,
  warningId,
}: {
  options: LaunchOptions;
  onChange: (next: LaunchOptions) => void;
  warningId: string;
}) {
  const { t } = useTranslation();
  const id = useId();
  const hintId = useId();
  const errorId = useId();
  const reserved = reservedLaunchArgument(options);
  const dangerous = dangerousExtraArgs(options);
  const describedBy = [hintId, reserved !== null && errorId, dangerous && warningId].filter(Boolean).join(" ");
  // The text as typed (blank lines too); the options keep the parsed arguments.
  const [text, setText] = useState(() => options.extraArgs.join("\n"));
  // Open from the start when there are some; then it is the user's to open or close.
  const [openAtFirst] = useState(() => options.extraArgs.length > 0);
  return (
    <details open={openAtFirst} className="group grid gap-2">
      <summary className="cursor-pointer text-sm font-medium select-none">{t("sessions.dialog.launch.advanced")}</summary>
      <div className="mt-2 grid gap-1.5">
        <Label htmlFor={id}>{t("sessions.dialog.launch.extraArgs")}</Label>
        <textarea
          id={id}
          value={text}
          rows={3}
          spellCheck={false}
          aria-describedby={describedBy}
          aria-invalid={reserved !== null || undefined}
          data-dangerous={dangerous || undefined}
          onChange={(event) => {
            setText(event.target.value);
            onChange({ ...options, extraArgs: parseExtraArgs(event.target.value) });
          }}
          className={cn(
            "w-full min-w-0 resize-y rounded-md border border-input bg-transparent px-3 py-2 font-mono text-xs shadow-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:bg-input/30",
            dangerous && DANGER,
          )}
        />
        {reserved !== null && (
          <p id={errorId} role="alert" className="text-xs text-destructive">
            {t("sessions.dialog.launch.reservedArgument", { flag: reserved })}
          </p>
        )}
        <p id={hintId} className="text-xs text-muted-foreground">
          {t("sessions.dialog.launch.extraArgsHint")}
        </p>
      </div>
    </details>
  );
}

/**
 * The launch options of the new-session dialog for the chosen provider: Claude's permission mode,
 * effort and model; Codex's sandbox, approval, model and bypass; extra arguments. Dangerous choices
 * (or extras) show in red with a warning line; an extra the app passes itself is refused inline. Mount one per project and provider: the extra arguments' text starts from `options`.
 */
export function LaunchOptionsFields({
  options,
  onChange,
}: {
  options: LaunchOptions;
  onChange: (next: LaunchOptions) => void;
}) {
  const { t } = useTranslation();
  const warningId = useId();
  const warning = dangerWarningKey(options);
  return (
    <fieldset className="grid gap-3">
      <legend className="mb-3 text-sm font-medium">{t("sessions.dialog.launch.legend")}</legend>
      {options.provider === "claude" ? (
        <ClaudeFields options={options} onChange={onChange} warningId={warningId} />
      ) : (
        <CodexFields options={options} onChange={onChange} warningId={warningId} />
      )}
      {warning !== null && <DangerWarning id={warningId}>{t(warning)}</DangerWarning>}
      <ExtraArgsField options={options} onChange={onChange} warningId={warningId} />
    </fieldset>
  );
}
