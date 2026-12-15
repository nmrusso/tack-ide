import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import type { ReviewErrorReason } from "@/features/reviews/domain/types";
import { matchesShortcut, useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";

interface CommentEditorProps {
  /** The text field's accessible name ("Comment on src/a.ts:3"). */
  label: string;
  /** Shown over the field (where the comment goes); the label stays for assistive tech only. */
  caption?: string;
  initial?: string;
  saveLabel: string;
  /** Resolves to why it was refused, or `null` once saved. */
  onSave: (body: string) => Promise<ReviewErrorReason | null>;
  onCancel: () => void;
}

/**
 * Writes a comment: takes the keyboard when it opens; `Ctrl+Enter` saves, `Esc` cancels (both
 * registered shortcuts). A refusal is shown under it and keeps the text.
 */
export function CommentEditor({ label, caption, initial = "", saveLabel, onSave, onCancel }: CommentEditorProps) {
  const { t } = useTranslation();
  const cancelTitle = useShortcutTitle(t("reviews.composer.cancel"), "review.cancelComment");
  const saveTitle = useShortcutTitle(saveLabel, "review.submitComment");
  const [body, setBody] = useState(initial);
  const [error, setError] = useState<ReviewErrorReason | null>(null);
  const [saving, setSaving] = useState(false);
  const fieldRef = useRef<HTMLTextAreaElement>(null);

  useEffect(() => {
    const field = fieldRef.current;
    if (!field) return;
    field.focus();
    field.setSelectionRange(field.value.length, field.value.length);
  }, []);

  const save = async () => {
    if (saving) return;
    setSaving(true);
    const reason = await onSave(body);
    setSaving(false);
    setError(reason);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    const native = event.nativeEvent;
    if (matchesShortcut("review.submitComment", native)) {
      event.preventDefault();
      event.stopPropagation();
      void save();
    } else if (matchesShortcut("review.cancelComment", native)) {
      event.preventDefault();
      event.stopPropagation();
      onCancel();
    }
  };

  return (
    <div className="flex flex-col gap-1.5">
      {caption !== undefined && <p className="truncate font-mono text-[11px] text-muted-foreground">{caption}</p>}
      <textarea
        ref={fieldRef}
        aria-label={label}
        value={body}
        rows={3}
        placeholder={t("reviews.composer.placeholder")}
        aria-invalid={error !== null}
        onChange={(event) => {
          setBody(event.target.value);
        }}
        onKeyDown={onKeyDown}
        className="w-full resize-y rounded-md border border-input bg-background px-2 py-1.5 text-xs text-foreground outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50 aria-invalid:border-destructive"
      />
      {error !== null && (
        <p role="alert" className="text-xs text-destructive">
          {t(`reviews.errors.${error}`)}
        </p>
      )}
      <div className="flex justify-end gap-1">
        <Button
          variant="ghost"
          size="xs"
          title={cancelTitle}
          onClick={onCancel}
        >
          {t("reviews.composer.cancel")}
        </Button>
        <Button
          size="xs"
          disabled={saving}
          title={saveTitle}
          onClick={() => void save()}
        >
          {saveLabel}
        </Button>
      </div>
    </div>
  );
}
