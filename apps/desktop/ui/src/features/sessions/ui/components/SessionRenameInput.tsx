import { useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAsyncSubmit } from "@/shared/hooks/useAsyncSubmit";
import { cn } from "@/shared/lib/utils";
import { useDialogOverlay } from "@/shared/state/overlays";
import { InlineEditInput } from "@/shared/ui/atoms/inline-edit-input";
import { ErrorLine } from "@/shared/ui/molecules/error-line";
import { validateSessionName } from "../../domain/sessionName";
import type { SessionErrorKind, SessionView } from "../../domain/types";
import { renameSession } from "../actions/sessionActions";
import { activateSession } from "../actions/workContextActions";
import { sessionErrorText } from "../i18n/sessionText";
import { useSessionsUiStore } from "../stores/sessionsUiStore";

interface SessionRenameInputProps {
  session: SessionView;
  /** What the session is shown as now (its name or "Claude 2"). */
  label: string;
  className?: string;
}

/**
 * Inline rename of a session (sidebar item or pane header): Enter saves (a refused name shows why and keeps editing), Esc cancels;
 * both give the keyboard back to the session's terminal. Leaving the field saves a valid change.
 */
export function SessionRenameInput({ session, label, className }: SessionRenameInputProps) {
  const { t } = useTranslation();
  const errorId = useId();
  const [value, setValue] = useState(session.name ?? "");
  const { error, setError, run } = useAsyncSubmit<SessionErrorKind>();
  const finished = useRef(false);
  // The field has the keyboard while it shows: a sidebar menu closing leaves it there.
  useDialogOverlay("session-rename", true);

  const finish = (refocus: boolean) => {
    if (finished.current) return;
    finished.current = true;
    useSessionsUiStore.getState().stopRename();
    if (refocus) activateSession(session.id);
  };

  const unchanged = () => value === (session.name ?? "");

  const save = (refocus: boolean) => {
    if (finished.current) return;
    if (unchanged()) {
      finish(refocus);
      return;
    }
    run(
      () => renameSession(session.id, value),
      () => {
        finish(refocus);
      },
    );
  };

  return (
    <div className={cn("relative flex min-w-0 items-center", className)}>
      <InlineEditInput
        value={value}
        label={t("sessions.item.rename", { name: label })}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? errorId : undefined}
        onValueChange={(next) => {
          setValue(next);
          setError(null);
        }}
        onSubmit={() => {
          save(true);
        }}
        onCancel={() => {
          finish(true);
        }}
        onLeave={() => {
          if (validateSessionName(value)) finish(false);
          else save(false);
        }}
        className="h-6 w-full min-w-24 px-1.5 text-sm"
      />
      <ErrorLine
        id={errorId}
        className="absolute top-full left-2 z-10 mt-1 w-max max-w-64 rounded-md border border-destructive/50 bg-card px-2 py-1 text-xs text-card-foreground shadow-lg"
      >
        {error && sessionErrorText(t, error)}
      </ErrorLine>
    </div>
  );
}
