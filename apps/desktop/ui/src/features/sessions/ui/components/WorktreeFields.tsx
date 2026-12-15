import { useId } from "react";
import { useTranslation } from "react-i18next";
import { Checkbox } from "@/shared/ui/atoms/checkbox";
import { Label } from "@/shared/ui/atoms/label";
import { NameField } from "@/shared/ui/molecules/name-field";

interface WorktreeFieldsProps {
  /** `ask`: a checkbox decides; `create`: the project always creates one (only its name is asked). */
  mode: "ask" | "create";
  create: boolean;
  onCreateChange: (create: boolean) => void;
  name: string;
  onNameChange: (name: string) => void;
  invalid: boolean;
  errorId: string;
}

/** The New session dialog's worktree part, for projects whose worktree mode is Ask or Create. */
export function WorktreeFields({ mode, create, onCreateChange, name, onNameChange, invalid, errorId }: WorktreeFieldsProps) {
  const { t } = useTranslation();
  const checkboxId = useId();
  const hintId = useId();
  return (
    <div className="grid gap-3">
      {mode === "ask" ? (
        <div className="flex items-start gap-2">
          <Checkbox
            id={checkboxId}
            checked={create}
            aria-describedby={hintId}
            onCheckedChange={(checked) => {
              onCreateChange(checked === true);
            }}
            className="mt-0.5"
          />
          <div className="grid gap-0.5">
            <Label htmlFor={checkboxId}>{t("projects.worktrees.dialog.create")}</Label>
            <span id={hintId} className="text-xs text-muted-foreground">
              {t("projects.worktrees.dialog.createHint")}
            </span>
          </div>
        </div>
      ) : (
        <p className="text-sm text-muted-foreground">{t("projects.worktrees.dialog.always")}</p>
      )}
      {create && (
        <NameField
          label={t("projects.worktrees.dialog.name")}
          placeholder={t("projects.worktrees.dialog.namePlaceholder")}
          value={name}
          onValueChange={onNameChange}
          invalid={invalid}
          errorId={errorId}
          monospace
        />
      )}
    </div>
  );
}
