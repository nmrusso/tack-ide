import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { PermissionSuggestion } from "@/features/inbox/domain/types";
import { Button } from "@/shared/ui/atoms/button";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { suggestionDestination, suggestionRule } from "../../domain/describeRequest";

interface AlwaysAllowProps {
  suggestion: PermissionSuggestion;
  disabled: boolean;
  onAllow: () => void;
}

/** One "always allow …" choice: the whole rule on its button, and where it is kept beside it. */
export function AlwaysAllow({ suggestion, disabled, onAllow }: AlwaysAllowProps) {
  const { t, i18n } = useTranslation();
  const whereId = useId();
  const where = suggestionDestination(t, suggestion);
  return (
    <div className="flex flex-wrap items-center gap-x-2 gap-y-0.5">
      <Button
        type="button"
        variant="outline"
        size="xs"
        disabled={disabled}
        aria-describedby={whereId}
        onClick={onAllow}
        className="h-auto min-h-6 max-w-full shrink py-0.5 text-left break-all whitespace-pre-wrap"
      >
        <span>
          <VisibleText>{t("inbox.actions.allowAlways", { rule: suggestionRule(t, i18n.language, suggestion) })}</VisibleText>
        </span>
      </Button>
      <span id={whereId} className="text-xs break-words text-muted-foreground">
        <VisibleText>{where === null ? t("inbox.actions.keptUnknown") : t("inbox.actions.keptIn", { where })}</VisibleText>
      </span>
    </div>
  );
}
