import { useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useSessionSetsStore, type SaveConcern } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { findSession, sessionLabel, type SessionErrorKind } from "@/features/sessions";
import { useAsyncSubmit } from "@/shared/hooks/useAsyncSubmit";
import { Button } from "@/shared/ui/atoms/button";
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/ui/atoms/dialog";
import { saveSessionForLater } from "../actions/savedSessionActions";
import { SetDialogContent, SetError } from "./SetDialogContent";

/** "Save for later" when it stops or loses something: what, before doing it. */
export function SaveForLaterForm({ sessionId, concerns }: { sessionId: string; concerns: readonly SaveConcern[] }) {
  const { t } = useTranslation();
  const errorId = useId();
  const cancelRef = useRef<HTMLButtonElement>(null);
  const [session] = useState(() => findSession(sessionId));
  const { busy, error, run } = useAsyncSubmit<SessionErrorKind>();
  if (!session) return null;

  const close = () => {
    useSessionSetsStore.getState().closeDialog();
  };

  return (
    <SetDialogContent onOpenFocus={() => cancelRef.current}>
      <DialogHeader>
        <DialogTitle>{t("sessionSets.later.ask.title", { name: sessionLabel(t, session) })}</DialogTitle>
        <DialogDescription asChild>
          <div className="grid gap-2">
            {concerns.map((concern) => (
              <p key={concern}>{t(`sessionSets.later.ask.${concern}`)}</p>
            ))}
          </div>
        </DialogDescription>
      </DialogHeader>
      <SetError id={errorId} error={error} />
      <DialogFooter>
        <Button ref={cancelRef} type="button" variant="ghost" onClick={close}>
          {t("sessionSets.later.ask.cancel")}
        </Button>
        <Button
          type="button"
          disabled={busy}
          onClick={() => {
            run(() => saveSessionForLater(sessionId), close);
          }}
        >
          {t("sessionSets.later.save")}
        </Button>
      </DialogFooter>
    </SetDialogContent>
  );
}
