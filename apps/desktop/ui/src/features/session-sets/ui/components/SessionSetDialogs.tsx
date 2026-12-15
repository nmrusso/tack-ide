import { useId, useRef, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useProjectsStore } from "@/features/projects";
import {
  useSessionsStore,
  validateSessionName,
  type SessionErrorKind,
} from "@/features/sessions";
import { findSet, useSessionSetsStore, type SessionSetDialog } from "@/features/session-sets/ui/stores/sessionSetsStore";
import { useAsyncSubmit } from "@/shared/hooks/useAsyncSubmit";
import { pickOption } from "@/shared/lib/list";
import { useDialogOverlay } from "@/shared/state/overlays";
import { Button } from "@/shared/ui/atoms/button";
import { Checkbox } from "@/shared/ui/atoms/checkbox";
import {
  Dialog,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/ui/atoms/dialog";
import { Label } from "@/shared/ui/atoms/label";
import { RadioGroup, RadioGroupItem } from "@/shared/ui/atoms/radio-group";
import { DialogForm } from "@/shared/ui/molecules/dialog-form";
import { NameField } from "@/shared/ui/molecules/name-field";
import {
  activeSetIn,
  deleteSessionSet,
  renameSessionSet,
  restoreSessionSet,
  saveSessionSet,
  type BeforeRestore,
} from "../actions/sessionSetActions";
import { SaveForLaterForm } from "./SaveForLaterForm";
import { SetDialogContent, SetError } from "./SetDialogContent";

const close = () => {
  useSessionSetsStore.getState().closeDialog();
};

const countOpen = (projectId: string) => useSessionsStore.getState().sessions.filter((s) => s.projectId === projectId).length;

/** A radio with its label. */
function Choice({ value, children }: { value: string; children: ReactNode }) {
  const id = useId();
  return (
    <div className="flex items-center gap-2">
      <RadioGroupItem id={id} value={value} />
      <Label htmlFor={id} className="font-normal">
        {children}
      </Label>
    </div>
  );
}

/** A checkbox with its label and a hint under it. */
function CheckField({
  checked,
  onChange,
  label,
  hint,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
  hint: string;
}) {
  const id = useId();
  const hintId = useId();
  return (
    <div className="flex items-start gap-2">
      <Checkbox
        id={id}
        checked={checked}
        aria-describedby={hintId}
        onCheckedChange={(value) => {
          onChange(value === true);
        }}
      />
      <div className="grid gap-1">
        <Label htmlFor={id}>{label}</Label>
        <p id={hintId} className="text-xs text-muted-foreground">
          {hint}
        </p>
      </div>
    </div>
  );
}

type SaveTarget = "update" | "new";
const SAVE_TARGETS: readonly SaveTarget[] = ["update", "new"];

/** "Save sessions as…" / "Save current set": a new set (named) or the active one; parks them unless kept open. */
function SaveSetForm({ projectId, mode }: { projectId: string; mode: "new" | "update" }) {
  const { t } = useTranslation();
  const errorId = useId();
  const nameRef = useRef<HTMLInputElement>(null);
  const saveRef = useRef<HTMLButtonElement>(null);
  const project = useProjectsStore((s) => s.projects.find((p) => p.id === projectId));
  const [count] = useState(() => countOpen(projectId));
  const [activeSet] = useState(() => activeSetIn(projectId));
  const [target, setTarget] = useState<SaveTarget>(mode === "update" && activeSet ? "update" : "new");
  const [name, setName] = useState("");
  const [keepOpen, setKeepOpen] = useState(false);
  const { busy, error, setError, run } = useAsyncSubmit<SessionErrorKind>();

  const submit = () => {
    const into = target === "update" && activeSet ? { kind: "update" as const, setId: activeSet.id } : { kind: "new" as const, name };
    run(() => saveSessionSet(projectId, into, keepOpen), close);
  };

  return (
    <SetDialogContent onOpenFocus={() => (target === "new" ? nameRef.current : saveRef.current)}>
      <DialogForm onSubmit={submit} checkboxesSubmit className="grid gap-5">
        <DialogHeader>
          <DialogTitle>{t("sessionSets.save.title")}</DialogTitle>
          <DialogDescription>{t("sessionSets.save.description", { count, project: project?.name ?? "" })}</DialogDescription>
        </DialogHeader>
        {activeSet && (
          <fieldset className="grid gap-3">
            <legend className="mb-3 text-sm font-medium">{t("sessionSets.save.target")}</legend>
            <RadioGroup
              value={target}
              onValueChange={(value) => {
                setTarget(value === "update" ? "update" : "new");
                setError(null);
              }}
              aria-label={t("sessionSets.save.target")}
            >
              {SAVE_TARGETS.map((value) => (
                <Choice key={value} value={value}>
                  {value === "update" ? t("sessionSets.save.update", { name: activeSet.name }) : t("sessionSets.save.new")}
                </Choice>
              ))}
            </RadioGroup>
          </fieldset>
        )}
        {target === "new" && (
          <NameField
            inputRef={nameRef}
            label={t("sessionSets.save.name")}
            placeholder={t("sessionSets.save.namePlaceholder")}
            value={name}
            onValueChange={(value) => {
              setName(value);
              setError(null);
            }}
            invalid={error !== null}
            errorId={errorId}
          />
        )}
        <CheckField
          checked={keepOpen}
          onChange={setKeepOpen}
          label={t("sessionSets.save.keepOpen")}
          hint={t("sessionSets.save.keepOpenHint")}
        />
        <SetError id={errorId} error={error} />
        <DialogFooter>
          <Button type="button" variant="ghost" onClick={close}>
            {t("sessionSets.save.cancel")}
          </Button>
          <Button ref={saveRef} type="submit" disabled={busy}>
            {busy ? t("sessionSets.save.saving") : t("sessionSets.save.save")}
          </Button>
        </DialogFooter>
      </DialogForm>
    </SetDialogContent>
  );
}

type RestoreChoice = "update" | "save" | "close" | "keep";
const RESTORE_CHOICES: readonly RestoreChoice[] = ["update", "save", "close", "keep"];

/** Restore when the project has open sessions: save them first (into its active set or a new one), close them, or keep them. */
function RestoreSetForm({ setId, forget: forgetAsked }: { setId: string; forget: boolean }) {
  const { t } = useTranslation();
  const errorId = useId();
  const restoreRef = useRef<HTMLButtonElement>(null);
  const [set] = useState(() => findSet(setId));
  const project = useProjectsStore((s) => s.projects.find((p) => p.id === set?.projectId));
  const [count] = useState(() => (set ? countOpen(set.projectId) : 0));
  const [activeSet] = useState(() => (set ? activeSetIn(set.projectId) : null));
  const [choice, setChoice] = useState<RestoreChoice>(activeSet ? "update" : "save");
  const [name, setName] = useState("");
  const [forget, setForget] = useState(forgetAsked);
  const { busy, error, setError, run } = useAsyncSubmit<SessionErrorKind>();
  if (!set) return null;

  const submit = () => {
    if (busy) return;
    let before: BeforeRestore;
    if (choice === "save") {
      const invalid = validateSessionName(name);
      if (invalid) {
        setError(invalid);
        return;
      }
      before = { kind: "save", name };
    } else if (choice === "update" && activeSet) {
      before = { kind: "update", setId: activeSet.id };
    } else {
      before = { kind: choice === "close" ? "close" : "keep" };
    }
    run(() => restoreSessionSet(set.id, { forget, before }), close);
  };

  return (
    <SetDialogContent onOpenFocus={() => restoreRef.current}>
      <DialogForm onSubmit={submit} checkboxesSubmit className="grid gap-5">
        <DialogHeader>
          <DialogTitle>{t("sessionSets.restore.title", { name: set.name })}</DialogTitle>
          <DialogDescription>{t("sessionSets.restore.description", { count, project: project?.name ?? "" })}</DialogDescription>
        </DialogHeader>
        <RadioGroup
          value={choice}
          onValueChange={(value) => {
            const next = pickOption(RESTORE_CHOICES, value);
            if (next === null) return;
            setChoice(next);
            setError(null);
          }}
          aria-label={t("sessionSets.restore.choices")}
        >
          {RESTORE_CHOICES.filter((value) => value !== "update" || activeSet).map((value) => (
            <Choice key={value} value={value}>
              {value === "update"
                ? t("sessionSets.restore.update", { name: activeSet?.name ?? "", count })
                : t(`sessionSets.restore.${value}`, { count })}
            </Choice>
          ))}
        </RadioGroup>
        {choice === "save" && (
          <NameField
            label={t("sessionSets.restore.name")}
            placeholder={t("sessionSets.save.namePlaceholder")}
            value={name}
            onValueChange={(value) => {
              setName(value);
              setError(null);
            }}
            invalid={error !== null}
            errorId={errorId}
          />
        )}
        <CheckField
          checked={forget}
          onChange={setForget}
          label={t("sessionSets.restore.forget")}
          hint={t("sessionSets.restore.forgetHint")}
        />
        <SetError id={errorId} error={error} />
        <DialogFooter>
          <Button type="button" variant="ghost" disabled={busy} onClick={close}>
            {t("sessionSets.restore.cancel")}
          </Button>
          <Button ref={restoreRef} type="submit" disabled={busy}>
            {busy ? t("sessionSets.restore.restoring") : t("sessionSets.restore.restore")}
          </Button>
        </DialogFooter>
      </DialogForm>
    </SetDialogContent>
  );
}

function RenameSetForm({ setId }: { setId: string }) {
  const { t } = useTranslation();
  const errorId = useId();
  const nameRef = useRef<HTMLInputElement>(null);
  const [set] = useState(() => findSet(setId));
  const [name, setName] = useState(set?.name ?? "");
  const { busy, error, setError, run } = useAsyncSubmit<SessionErrorKind>();
  if (!set) return null;

  const submit = () => {
    run(() => renameSessionSet(set.id, name), close);
  };

  return (
    <SetDialogContent
      onOpenFocus={() => {
        nameRef.current?.select();
        return nameRef.current;
      }}
    >
      <DialogForm onSubmit={submit} className="grid gap-5">
        <DialogHeader>
          <DialogTitle>{t(set.kind === "single" ? "sessionSets.later.renameTitle" : "sessionSets.rename.title")}</DialogTitle>
          <DialogDescription className="sr-only">{set.name}</DialogDescription>
        </DialogHeader>
        <NameField
          inputRef={nameRef}
          label={t("sessionSets.rename.name")}
          value={name}
          onValueChange={(value) => {
            setName(value);
            setError(null);
          }}
          invalid={error !== null}
          errorId={errorId}
        />
        <SetError id={errorId} error={error} />
        <DialogFooter>
          <Button type="button" variant="ghost" onClick={close}>
            {t("sessionSets.rename.cancel")}
          </Button>
          <Button type="submit" disabled={busy}>
            {t("sessionSets.rename.save")}
          </Button>
        </DialogFooter>
      </DialogForm>
    </SetDialogContent>
  );
}

function DeleteSetForm({ setId }: { setId: string }) {
  const { t } = useTranslation();
  const errorId = useId();
  const cancelRef = useRef<HTMLButtonElement>(null);
  const [set] = useState(() => findSet(setId));
  const { busy, error, run } = useAsyncSubmit<SessionErrorKind>();
  if (!set) return null;

  const confirm = () => {
    run(() => deleteSessionSet(set.id), close);
  };

  return (
    <SetDialogContent onOpenFocus={() => cancelRef.current}>
      <DialogHeader>
        <DialogTitle>{t("sessionSets.delete.title", { name: set.name })}</DialogTitle>
        <DialogDescription>
          {set.kind === "single"
            ? t("sessionSets.later.deleteDescription")
            : t("sessionSets.delete.description", { count: set.sessionCount })}
        </DialogDescription>
      </DialogHeader>
      <SetError id={errorId} error={error} />
      <DialogFooter>
        <Button ref={cancelRef} type="button" variant="ghost" onClick={close}>
          {t("sessionSets.delete.cancel")}
        </Button>
        <Button type="button" variant="destructive" disabled={busy} onClick={confirm}>
          {t("sessionSets.delete.confirm")}
        </Button>
      </DialogFooter>
    </SetDialogContent>
  );
}

function DialogBody({ dialog }: { dialog: SessionSetDialog }) {
  switch (dialog.kind) {
    case "save":
      return <SaveSetForm projectId={dialog.projectId} mode={dialog.mode} />;
    case "restore":
      return <RestoreSetForm setId={dialog.setId} forget={dialog.forget} />;
    case "rename":
      return <RenameSetForm setId={dialog.setId} />;
    case "delete":
      return <DeleteSetForm setId={dialog.setId} />;
    case "saveForLater":
      return <SaveForLaterForm sessionId={dialog.sessionId} concerns={dialog.concerns} />;
  }
}

/**
 * The dialogs of session sets (one at a time, from the sets store): save, restore over open
 * sessions, rename and delete (confirmed), and saving one session for later when that stops or loses
 * something. Each one gives the keyboard back to the active session's
 * terminal when it closes. Mount once, at the app's root.
 */
export function SessionSetDialogs() {
  const dialog = useSessionSetsStore((s) => s.dialog);
  const key = dialog ? JSON.stringify(dialog) : "none";
  useDialogOverlay("session-set", dialog !== null);
  return (
    <Dialog
      open={dialog !== null}
      onOpenChange={(open) => {
        if (!open) close();
      }}
    >
      {dialog && <DialogBody key={key} dialog={dialog} />}
    </Dialog>
  );
}
