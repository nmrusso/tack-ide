import { useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { Button } from "@/shared/ui/atoms/button";

/**
 * The branch "on the branch" compares against, for the whole repository. It takes the
 * keyboard when it opens; `onDone` once the base was changed.
 */
export function BaseBranchForm({ current, onDone }: { current: string; onDone: () => void }) {
  const { t } = useTranslation();
  const inputId = useId();
  const inputRef = useRef<HTMLInputElement>(null);
  const [value, setValue] = useState(current);
  const error = useChangesStore((s) => s.baseBranchError);
  const busy = useChangesStore((s) => s.settingBaseBranch);
  const branch = value.trim();

  useEffect(() => {
    inputRef.current?.focus();
  }, []);

  return (
    <form
      className="flex flex-col gap-1"
      onSubmit={(event) => {
        event.preventDefault();
        if (branch.length === 0 || branch === current) return;
        void useChangesStore
          .getState()
          .setBaseBranch(branch)
          .then((done) => {
            if (done) onDone();
          });
      }}
    >
      <label htmlFor={inputId} className="text-xs text-muted-foreground">
        {t("changes.base.label")}
      </label>
      <div className="flex gap-1">
        <input
          ref={inputRef}
          id={inputId}
          value={value}
          spellCheck={false}
          autoComplete="off"
          onChange={(event) => {
            setValue(event.target.value);
          }}
          className="h-6 min-w-0 flex-1 rounded-md border border-input bg-transparent px-2 font-mono text-xs outline-none focus-visible:ring-2 focus-visible:ring-ring/50"
        />
        <Button type="submit" variant="outline" size="xs" disabled={busy || branch.length === 0 || branch === current}>
          {t("changes.base.apply")}
        </Button>
      </div>
      {error && (
        <p role="alert" className="text-xs text-destructive">
          {error === "invalidInput" || error === "notFound"
            ? t(`changes.base.errors.${error}`)
            : t(`changes.errors.${error}`)}
        </p>
      )}
    </form>
  );
}
