import { useId, useState, type SyntheticEvent } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView } from "@/bindings";
import type { ProjectErrorKind, WorktreeMode } from "@/features/projects/domain/types";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { pickOption } from "@/shared/lib/list";
import { Button } from "@/shared/ui/atoms/button";
import { DialogFooter } from "@/shared/ui/atoms/dialog";
import { Input } from "@/shared/ui/atoms/input";
import { Label } from "@/shared/ui/atoms/label";
import { RadioGroup, RadioGroupItem } from "@/shared/ui/atoms/radio-group";

const MODES: readonly WorktreeMode[] = ["off", "create", "ask"];

function ModeOption({ mode }: { mode: WorktreeMode }) {
  const { t } = useTranslation();
  const id = useId();
  const hintId = useId();
  return (
    <div className="flex items-start gap-3">
      <RadioGroupItem id={id} value={mode} aria-describedby={hintId} className="mt-0.5" />
      <div className="grid gap-0.5">
        <Label htmlFor={id}>{t(`projects.worktrees.settings.modes.${mode}`)}</Label>
        <span id={hintId} className="text-xs text-muted-foreground">
          {t(`projects.worktrees.settings.modeHints.${mode}`)}
        </span>
      </div>
    </div>
  );
}

/**
 * Project settings → Worktrees: whether new sessions get their own worktree (Off, always, or asked in
 * the New session dialog) and how it is named. Mounted per opening, so it starts from the project as
 * saved; `onDone` closes the dialog (saved or cancelled).
 */
export function WorktreeSettingsPage({ project, onDone }: { project: ProjectView; onDone: () => void }) {
  const { t } = useTranslation();
  const templateId = useId();
  const hintId = useId();
  const errorId = useId();
  const [mode, setMode] = useState<WorktreeMode>(project.worktreeMode);
  const [template, setTemplate] = useState(project.worktreeNameTemplate);
  const [error, setError] = useState<ProjectErrorKind | null>(null);
  const [saving, setSaving] = useState(false);
  const templateRefused = error === "invalidInput";

  const submit = (event: SyntheticEvent) => {
    event.preventDefault();
    if (saving) return;
    setSaving(true);
    setError(null);
    void useProjectsStore
      .getState()
      .saveSettings(project.id, mode, template.trim())
      .then((refused) => {
        if (!refused) {
          onDone();
          return;
        }
        setError(refused);
        setSaving(false);
      });
  };

  return (
    <form onSubmit={submit} className="grid gap-5">
      <p className="text-sm text-muted-foreground">{t("projects.worktrees.settings.description", { project: project.name })}</p>

      <fieldset className="grid gap-3">
        <legend className="mb-3 text-sm font-medium">{t("projects.worktrees.settings.mode")}</legend>
        <RadioGroup
          value={mode}
          onValueChange={(value) => {
            const next = pickOption(MODES, value);
            if (next === null) return;
            setMode(next);
            setError(null);
          }}
          aria-label={t("projects.worktrees.settings.mode")}
        >
          {MODES.map((option) => (
            <ModeOption key={option} mode={option} />
          ))}
        </RadioGroup>
      </fieldset>

      <div className="grid gap-2">
        <Label htmlFor={templateId}>{t("projects.worktrees.settings.template")}</Label>
        <Input
          id={templateId}
          value={template}
          className="font-mono"
          aria-invalid={templateRefused ? true : undefined}
          aria-describedby={templateRefused ? `${hintId} ${errorId}` : hintId}
          onChange={(event) => {
            setTemplate(event.target.value);
            setError(null);
          }}
        />
        <span id={hintId} className="text-xs text-muted-foreground">
          {t("projects.worktrees.settings.templateHint")}
        </span>
      </div>

      {error && (
        <p id={errorId} role="alert" className="text-sm text-destructive">
          {error === "invalidInput" ? t("projects.worktrees.settings.invalidTemplate") : t(`projects.errors.${error}`)}
        </p>
      )}

      <DialogFooter>
        <Button type="button" variant="ghost" onClick={onDone}>
          {t("projects.worktrees.settings.cancel")}
        </Button>
        <Button type="submit" disabled={saving}>
          {saving ? t("projects.worktrees.settings.saving") : t("projects.worktrees.settings.save")}
        </Button>
      </DialogFooter>
    </form>
  );
}
