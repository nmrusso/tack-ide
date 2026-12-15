import { useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { formatDateTime, formatRelativeTime } from "@/shared/lib/relativeTime";
import { Button } from "@/shared/ui/atoms/button";
import { Checkbox } from "@/shared/ui/atoms/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/ui/atoms/dialog";
import { DialogForm } from "@/shared/ui/molecules/dialog-form";
import { ErrorLine } from "@/shared/ui/molecules/error-line";
import { ProviderIcon } from "@/features/providers";
import type { RestorableSession, RestoredSession } from "../../domain/types";
import { restoreSession } from "../actions/sessionActions";
import { useRestoreStore, type RestoreFn } from "../stores/restoreStore";

export interface RestoreSessionsDialogProps {
  /**
   * Restores one session. Default: `restoreSession`, which resumes it in its own xterm of the
   * terminal pool (output from the first byte, input once its CLI runs).
   */
  restore?: RestoreFn;
  /**
   * The dialog closed (restored, not now, or discarded) with every session it restored. The app
   * shows them and puts the keyboard in the first one's terminal.
   */
  onFinished?: (restored: RestoredSession[]) => void;
}

interface ProjectGroup {
  projectId: string;
  projectName: string;
  projectRoot: string;
  projectOpen: boolean;
  sessions: RestorableSession[];
}

/** Sessions grouped by project, projects in the order their first session comes. */
function groupByProject(sessions: readonly RestorableSession[]): ProjectGroup[] {
  const groups = new Map<string, ProjectGroup>();
  for (const session of sessions) {
    let group = groups.get(session.projectId);
    if (!group) {
      group = {
        projectId: session.projectId,
        projectName: session.projectName,
        projectRoot: session.projectRoot,
        projectOpen: session.projectOpen,
        sessions: [],
      };
      groups.set(session.projectId, group);
    }
    group.sessions.push(session);
  }
  return [...groups.values()];
}

function SessionRow({ session, now }: { session: RestorableSession; now: number }) {
  const { t, i18n } = useTranslation();
  const checkboxId = useId();
  const detailsId = useId();
  const selected = useRestoreStore((s) => s.selectedIds.includes(session.id));
  const failure = useRestoreStore((s) => s.failures[session.id]);
  const busy = useRestoreStore((s) => s.busy);
  const toggle = useRestoreStore((s) => s.toggle);
  const provider = t(`providers.names.${session.provider}`);
  const label = session.name ?? t("sessions.restore.fallbackName", { provider });
  const reason = session.notRestorableReason;

  return (
    <li className="flex items-start gap-3 py-1.5">
      <Checkbox
        id={checkboxId}
        className="mt-0.5"
        checked={selected}
        disabled={!session.restorable || busy}
        aria-describedby={detailsId}
        onCheckedChange={(checked) => {
          toggle(session.id, checked === true);
        }}
      />
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <label htmlFor={checkboxId} className="flex items-center gap-1.5 text-sm font-medium">
          <ProviderIcon provider={session.provider} />
          <span className="truncate">{label}</span>
        </label>
        <p id={detailsId} className="flex flex-wrap gap-x-2 text-xs text-muted-foreground">
          {session.name && <span>{provider}</span>}
          <time
            dateTime={new Date(session.lastActiveAt).toISOString()}
            title={formatDateTime(session.lastActiveAt, i18n.language)}
          >
            {t("sessions.restore.lastActive", {
              when: formatRelativeTime(session.lastActiveAt, now, i18n.language),
            })}
          </time>
          {reason && <span className="w-full">{t(`sessions.restore.blockers.${reason}`)}</span>}
          {failure && <span className="w-full text-destructive">{t(`sessions.restore.errors.${failure}`)}</span>}
        </p>
      </div>
    </li>
  );
}

function RestoreForm({ restore }: { restore: RestoreFn }) {
  const { t } = useTranslation();
  const restoreRef = useRef<HTMLButtonElement>(null);
  const sessions = useRestoreStore((s) => s.sessions);
  const busy = useRestoreStore((s) => s.busy);
  const discardError = useRestoreStore((s) => s.discardError);
  const nothingSelected = useRestoreStore((s) => s.selectedIds.length === 0);
  const { restoreSelected, postpone, discardAll } = useRestoreStore.getState();
  // Times are relative to when the dialog opened (no ticking clock).
  const [now] = useState(Date.now);

  const submit = () => {
    if (busy || nothingSelected) return;
    void restoreSelected(restore);
  };

  return (
    <DialogContent
      className="sm:max-w-xl"
      onOpenAutoFocus={(event) => {
        if (restoreRef.current?.disabled) return;
        event.preventDefault();
        restoreRef.current?.focus();
      }}
      // The app decides where the keyboard goes next (`onFinished`): a restored session's terminal.
      onCloseAutoFocus={(event) => {
        event.preventDefault();
      }}
    >
      <DialogBoundary>
        {/* Enter restores from anywhere in the dialog, a checkbox included. */}
        <DialogForm onSubmit={submit} checkboxesSubmit className="grid gap-4">
          <DialogHeader>
            <DialogTitle>{t("sessions.restore.title")}</DialogTitle>
            <DialogDescription>{t("sessions.restore.description")}</DialogDescription>
          </DialogHeader>

          <div role="group" aria-label={t("sessions.restore.label")} className="flex max-h-[50vh] flex-col gap-3 overflow-y-auto">
            {groupByProject(sessions).map((group) => (
              <fieldset key={group.projectId} className="flex flex-col">
                <legend title={group.projectRoot} className="text-xs font-semibold text-muted-foreground uppercase">
                  {group.projectName}
                </legend>
                {!group.projectOpen && (
                  <p className="text-xs text-muted-foreground">{t("sessions.restore.projectClosed")}</p>
                )}
                <ul className="flex flex-col">
                  {group.sessions.map((session) => (
                    <SessionRow key={session.id} session={session} now={now} />
                  ))}
                </ul>
              </fieldset>
            ))}
          </div>

          <ErrorLine>
            {discardError && t("sessions.restore.errors.discard", { reason: t(`sessions.restore.errors.${discardError}`) })}
          </ErrorLine>

          <DialogFooter className="sm:justify-between">
            <Button
              type="button"
              variant="ghost"
              disabled={busy}
              onClick={() => {
                void discardAll();
              }}
            >
              {t("sessions.restore.discardAll")}
            </Button>
            <div className="flex flex-col-reverse gap-2 sm:flex-row">
              <Button type="button" variant="outline" disabled={busy} onClick={postpone}>
                {t("sessions.restore.later")}
              </Button>
              <Button ref={restoreRef} type="submit" disabled={busy || nothingSelected}>
                {busy ? t("sessions.restore.restoring") : t("sessions.restore.restore")}
              </Button>
            </div>
          </DialogFooter>
        </DialogForm>
      </DialogBoundary>
    </DialogContent>
  );
}

/**
 * "Restore your sessions" (TECHNICAL.md §4.2): shown once at startup when the previous run left
 * sessions open. Mount it only when the database accepts changes (restoring and discarding save).
 * Decisions on Restore selected / Not now / Discard all: see `restoreStore`.
 */
export function RestoreSessionsDialog({ restore = restoreSession, onFinished }: RestoreSessionsDialogProps) {
  const phase = useRestoreStore((s) => s.phase);
  const wasOpen = useRef(false);
  const finished = useRef(onFinished);
  useEffect(() => {
    finished.current = onFinished;
  });

  useEffect(() => {
    void useRestoreStore.getState().load();
  }, []);

  useEffect(() => {
    if (phase === "open") wasOpen.current = true;
    if (phase === "closed" && wasOpen.current) {
      wasOpen.current = false;
      finished.current?.(useRestoreStore.getState().restored);
    }
  }, [phase]);

  return (
    <Dialog
      open={phase === "open"}
      onOpenChange={(open) => {
        if (!open) useRestoreStore.getState().postpone();
      }}
    >
      {phase === "open" && <RestoreForm restore={restore} />}
    </Dialog>
  );
}
