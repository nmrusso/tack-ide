import { useCallback, useEffect, useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { Button } from "@/shared/ui/atoms/button";
import { DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/shared/ui/atoms/dialog";
import { Label } from "@/shared/ui/atoms/label";
import { RadioGroup } from "@/shared/ui/atoms/radio-group";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { DialogForm } from "@/shared/ui/molecules/dialog-form";
import { ErrorLine } from "@/shared/ui/molecules/error-line";
import { focusActiveSession } from "../actions/workContextActions";
import { useNewSessionForm } from "../hooks/useNewSessionForm";
import { sessionErrorText } from "../i18n/sessionText";
import { useSessionsUiStore } from "../stores/sessionsUiStore";
import { LaunchOptionsFields } from "./LaunchOptionsFields";
import { ProviderOption } from "./ProviderOption";
import { WorktreeFields } from "./WorktreeFields";

/** Nothing in the dialog has the keyboard: it is on the dialog itself, on a control now disabled, or nowhere. */
function isFocusUnplaced(dialog: HTMLElement): boolean {
  const focused = document.activeElement;
  return focused === null || focused === document.body || focused === dialog || (dialog.contains(focused) && focused.matches(":disabled"));
}

/** The New session dialog's body; mounted per opening, so every opening starts fresh. */
export function NewSessionForm({ onCreated }: { onCreated: () => void }) {
  const { t } = useTranslation();
  const projectId = useId();
  const errorId = useId();
  const contentRef = useRef<HTMLDivElement>(null);
  const chosenProviderRef = useRef<HTMLButtonElement>(null);
  const form = useNewSessionForm(onCreated);
  const { provider, providers, openedFor } = form;

  // The keyboard starts on the chosen provider (Enter creates from there), or on the dialog while there is none.
  const focusChosenProvider = useCallback(() => {
    (chosenProviderRef.current ?? contentRef.current)?.focus();
  }, []);

  // The providers may be detected after opening, or again: the keyboard goes to the chosen one then, unless
  // the user took it somewhere else.
  useEffect(() => {
    if (contentRef.current && isFocusUnplaced(contentRef.current)) focusChosenProvider();
  }, [provider, providers, focusChosenProvider]);

  return (
    <DialogContent
      ref={contentRef}
      onOpenAutoFocus={(event) => {
        event.preventDefault();
        focusChosenProvider();
      }}
      onCloseAutoFocus={(event) => {
        // The keyboard goes back to the active session's terminal (the new one, after creating).
        event.preventDefault();
        focusActiveSession();
      }}
    >
      <DialogBoundary>
        {/* Enter creates from anywhere in the form, a radio included (a select opens, a checkbox does nothing). */}
        <DialogForm onSubmit={form.submit} className="grid gap-5">
          <DialogHeader>
            <DialogTitle className="min-w-0 leading-snug break-words">
              {openedFor ? t("sessions.project.newIn", { project: openedFor.name }) : t("sessions.dialog.title")}
            </DialogTitle>
            <DialogDescription>{t("sessions.dialog.description")}</DialogDescription>
          </DialogHeader>

          <fieldset className="grid gap-3">
            <legend className="mb-3 text-sm font-medium">{t("sessions.dialog.provider")}</legend>
            {form.providers === null ? (
              <p role="status" className="text-sm text-muted-foreground">
                {t("sessions.dialog.detecting")}
              </p>
            ) : (
              <>
                <RadioGroup
                  value={form.provider ?? ""}
                  onValueChange={form.chooseProvider}
                  aria-label={t("sessions.dialog.provider")}
                >
                  {form.providers.map((p) => (
                    <ProviderOption key={p.kind} provider={p} radioRef={p.kind === provider ? chosenProviderRef : null} />
                  ))}
                </RadioGroup>
                {form.providers.length === 0 && (
                  <p className="text-sm text-destructive">{t("sessions.dialog.detectFailed")}</p>
                )}
                {form.providers.length > 0 && form.available.length === 0 && (
                  <p className="text-sm text-destructive">{t("sessions.dialog.noneAvailable")}</p>
                )}
              </>
            )}
          </fieldset>

          {openedFor === null && (
            <div className="grid gap-2">
              <Label htmlFor={projectId}>{t("sessions.dialog.project")}</Label>
              <Select value={form.project} onValueChange={form.setProject}>
                <SelectTrigger id={projectId}>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {form.projects.map((p) => (
                    <SelectItem key={p.id} value={p.id} title={p.root}>
                      {p.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          )}

          {form.worktreeMode !== "off" && (
            <WorktreeFields
              mode={form.worktreeMode}
              create={form.withWorktree}
              onCreateChange={form.changeCreateWorktree}
              name={form.worktreeName}
              onNameChange={form.changeWorktreeName}
              invalid={form.worktreeNameRefused}
              errorId={errorId}
            />
          )}

          {form.launchKey !== null &&
            (form.launch ? (
              <LaunchOptionsFields key={form.launchKey} options={form.launch} onChange={form.changeLaunch} />
            ) : (
              <p role="status" className="text-sm text-muted-foreground">
                {t("sessions.dialog.launch.loading")}
              </p>
            ))}

          <ErrorLine id={errorId} className="break-words">
            {form.error && sessionErrorText(t, form.error, form.errorMessage)}
          </ErrorLine>

          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              onClick={() => {
                useSessionsUiStore.getState().setDialogOpen(false);
              }}
            >
              {t("sessions.dialog.cancel")}
            </Button>
            <Button type="submit" disabled={!form.canCreate}>
              {form.creating ? t("sessions.dialog.creating") : t("sessions.dialog.create")}
            </Button>
          </DialogFooter>
        </DialogForm>
      </DialogBoundary>
    </DialogContent>
  );
}
