import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { useShallow } from "zustand/react/shallow";
import { useRunSendStore } from "@/features/runs/ui/stores/runSendStore";
import { focusActiveSession, sessionLabel, useSessionsStore } from "@/features/sessions";
import { Button } from "@/shared/ui/atoms/button";
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/ui/atoms/dialog";
import { deliverRunMessage } from "../actions/sendRunOutput";

/**
 * "Send to which session?": a run whose session is closed sends its message to the session of its
 * project the user picks (TECHNICAL.md §5, Runs and preview). Mounted once.
 */
export function RunSendPicker() {
  const { t } = useTranslation();
  const pending = useRunSendStore((s) => s.pending);
  const close = useRunSendStore((s) => s.close);
  const projectId = pending?.projectId ?? null;
  const sessions = useSessionsStore(useShallow((s) => s.sessions.filter((session) => session.projectId === projectId)));

  return (
    <Dialog
      open={pending !== null}
      onOpenChange={(open) => {
        if (!open) close();
      }}
    >
      <DialogContent
        className="sm:max-w-md"
        onCloseAutoFocus={(event) => {
          // Click = type: the keyboard goes back to the terminal (the chosen session's, once typed).
          event.preventDefault();
          focusActiveSession();
        }}
      >
        <DialogBoundary>
          <DialogHeader>
            <DialogTitle>{t("runs.send.picker.title")}</DialogTitle>
            <DialogDescription>{t("runs.send.picker.description")}</DialogDescription>
          </DialogHeader>
          <ul className="flex flex-col gap-1">
            {sessions.map((session) => (
              <li key={session.id}>
                <Button
                  variant="outline"
                  className="w-full justify-start"
                  onClick={() => {
                    if (!pending) return;
                    close();
                    void deliverRunMessage(pending.text, session.id, { runName: pending.runName, kind: pending.kind });
                  }}
                >
                  {sessionLabel(t, session)}
                </Button>
              </li>
            ))}
          </ul>
          <DialogFooter>
            <Button variant="ghost" onClick={close}>
              {t("runs.send.picker.cancel")}
            </Button>
          </DialogFooter>
        </DialogBoundary>
      </DialogContent>
    </Dialog>
  );
}
