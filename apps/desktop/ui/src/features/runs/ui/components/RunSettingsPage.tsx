import { Pencil, Plus, RotateCcw, Trash2, X } from "lucide-react";
import { useEffect, useId, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView } from "@/bindings";
import type { WorkContext } from "@/features/projects";
import type { RunConfiguration } from "@/features/runs/domain/types";
import { useRunContextOf } from "@/features/runs/ui/stores/runContext";
import { useRunsStore } from "@/features/runs/ui/stores/runsStore";
import { configurationsKey, NO_CONFIGURATIONS } from "@/features/runs/domain/runs";
import { Button } from "@/shared/ui/atoms/button";
import { Input } from "@/shared/ui/atoms/input";
import { Label } from "@/shared/ui/atoms/label";
import { deleteRunConfiguration, saveRunConfiguration } from "../actions/runConfigurationActions";
import { runErrorText } from "../actions/runActions";
import {
  emptyRunForm,
  formOfConfiguration,
  runFormProblem,
  type RunConfigurationForm,
  type RunFormProblem,
} from "../../domain/runConfigurationForm";
import { useWorktreeLabel } from "../hooks/runText";

/** A message kept untranslated, so it follows a language switch: a form problem or a backend failure. */
type RunSettingsMessage = { problem: RunFormProblem } | { failure: unknown };

function MessageAlert({ message }: { message: RunSettingsMessage | null }) {
  const { t } = useTranslation();
  if (message === null) return null;
  return (
    <p role="alert" className="text-xs text-destructive">
      {"problem" in message ? t(`runs.settings.form.${message.problem}`) : runErrorText(message.failure)}
    </p>
  );
}

function Field({ label, hint, children, id }: { label: string; hint?: string; children: ReactNode; id: string }) {
  return (
    <div className="grid gap-1">
      <Label htmlFor={id} className="text-xs">
        {label}
      </Label>
      {children}
      {hint && <span className="text-[11px] text-muted-foreground">{hint}</span>}
    </div>
  );
}

/** The form of one configuration (new, or a change of a detected or saved one). */
function ConfigurationEditor({
  projectId,
  initial,
  onDone,
}: {
  projectId: string;
  initial: RunConfigurationForm;
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const ids = { name: useId(), command: useId(), cwd: useId(), portVar: useId(), portDefault: useId(), url: useId() };
  const [form, setForm] = useState(initial);
  const [error, setError] = useState<RunSettingsMessage | null>(null);
  const [saving, setSaving] = useState(false);
  const change = (patch: Partial<RunConfigurationForm>) => {
    setForm((current) => ({ ...current, ...patch }));
    setError(null);
  };

  return (
    <form
      aria-label={initial.key === null ? t("runs.settings.form.newTitle") : t("runs.settings.form.editTitle", { name: initial.name })}
      className="grid gap-3 rounded-md border border-border p-3"
      onSubmit={(event) => {
        event.preventDefault();
        const problem = runFormProblem(form);
        if (problem) {
          setError({ problem });
          return;
        }
        setSaving(true);
        saveRunConfiguration(projectId, form).then(
          onDone,
          (failure: unknown) => {
            setSaving(false);
            setError({ failure });
          },
        );
      }}
    >
      <h4 className="text-sm font-medium">
        {initial.key === null ? t("runs.settings.form.newTitle") : t("runs.settings.form.editTitle", { name: initial.name })}
      </h4>
      <div className="grid grid-cols-2 gap-3">
        <Field id={ids.name} label={t("runs.settings.form.name")}>
          <Input id={ids.name} value={form.name} className="h-8 text-xs" onChange={(e) => { change({ name: e.target.value }); }} />
        </Field>
        <Field id={ids.cwd} label={t("runs.settings.form.cwd")} hint={t("runs.settings.form.cwdHint")}>
          <Input id={ids.cwd} value={form.cwd} className="h-8 font-mono text-xs" onChange={(e) => { change({ cwd: e.target.value }); }} />
        </Field>
      </div>
      <Field id={ids.command} label={t("runs.settings.form.command")} hint={t("runs.settings.form.commandHint")}>
        <Input id={ids.command} value={form.command} className="h-8 font-mono text-xs" onChange={(e) => { change({ command: e.target.value }); }} />
      </Field>
      <fieldset className="grid gap-1.5">
        <legend className="mb-1 text-xs font-medium">{t("runs.settings.form.env")}</legend>
        {form.env.map((variable) => (
          <div key={variable.id} className="flex items-center gap-1.5">
            <Input
              aria-label={t("runs.settings.form.envName")}
              placeholder={t("runs.settings.form.envName")}
              value={variable.name}
              className="h-7 w-40 font-mono text-xs"
              onChange={(e) => {
                change({ env: form.env.map((v) => (v.id === variable.id ? { ...v, name: e.target.value } : v)) });
              }}
            />
            <Input
              aria-label={t("runs.settings.form.envValue")}
              placeholder={t("runs.settings.form.envValue")}
              value={variable.value}
              className="h-7 flex-1 font-mono text-xs"
              onChange={(e) => {
                change({ env: form.env.map((v) => (v.id === variable.id ? { ...v, value: e.target.value } : v)) });
              }}
            />
            <Button
              type="button"
              variant="ghost"
              size="icon-xs"
              aria-label={t("runs.settings.form.envRemove", { name: variable.name })}
              onClick={() => {
                change({ env: form.env.filter((v) => v.id !== variable.id) });
              }}
            >
              <X aria-hidden />
            </Button>
          </div>
        ))}
        <Button
          type="button"
          variant="ghost"
          size="xs"
          className="justify-self-start"
          onClick={() => {
            change({ env: [...form.env, { id: crypto.randomUUID(), name: "", value: "" }] });
          }}
        >
          <Plus aria-hidden />
          {t("runs.settings.form.envAdd")}
        </Button>
      </fieldset>
      <div className="grid grid-cols-2 gap-3">
        <Field id={ids.portVar} label={t("runs.settings.form.port")} hint={t("runs.settings.form.portHint")}>
          <Input id={ids.portVar} value={form.portVar} placeholder="PORT" className="h-8 font-mono text-xs" onChange={(e) => { change({ portVar: e.target.value }); }} />
        </Field>
        <Field id={ids.portDefault} label={t("runs.settings.form.portDefault")}>
          <Input
            id={ids.portDefault}
            inputMode="numeric"
            value={form.portDefault}
            placeholder="5173"
            className="h-8 font-mono text-xs"
            onChange={(e) => { change({ portDefault: e.target.value }); }}
          />
        </Field>
      </div>
      <Field id={ids.url} label={t("runs.settings.form.urlPattern")} hint={t("runs.settings.form.urlPatternHint")}>
        <Input id={ids.url} value={form.urlPattern} className="h-8 font-mono text-xs" onChange={(e) => { change({ urlPattern: e.target.value }); }} />
      </Field>
      <MessageAlert message={error} />
      <div className="flex justify-end gap-2">
        <Button type="button" variant="ghost" size="sm" onClick={onDone}>
          {t("runs.settings.form.cancel")}
        </Button>
        <Button type="submit" size="sm" disabled={saving}>
          {saving ? t("runs.settings.form.saving") : t("runs.settings.form.save")}
        </Button>
      </div>
    </form>
  );
}

/** One configuration in the list: name, command, where it comes from; Edit, and Delete or Undo changes. */
function ConfigurationRow({
  configuration,
  onEdit,
  onError,
}: {
  configuration: RunConfiguration;
  onEdit: () => void;
  onError: (message: RunSettingsMessage | null) => void;
}) {
  const { t } = useTranslation();
  const detected = configuration.origin !== "userDefined";
  const badge = !detected ? t("runs.settings.yours") : configuration.saved ? t("runs.settings.changed") : t("runs.settings.detected");
  const remove = () => {
    onError(null);
    deleteRunConfiguration(configuration).catch((failure: unknown) => {
      onError({ failure });
    });
  };
  return (
    <li data-run-configuration={configuration.key} className="flex items-center gap-2 rounded-md border border-border px-2 py-1.5 text-xs">
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span className="flex items-center gap-1.5">
          <span className="truncate font-medium">{configuration.name}</span>
          <span className="shrink-0 rounded-sm bg-muted px-1 text-[10px] text-muted-foreground">{badge}</span>
          <span className="shrink-0 text-[10px] text-muted-foreground">{t(`runs.origin.${configuration.origin}`)}</span>
        </span>
        <code className="truncate font-mono text-[11px] text-muted-foreground" title={configuration.command}>
          {configuration.cwd ? `${configuration.cwd} $ ${configuration.command}` : configuration.command}
        </code>
      </div>
      <Button variant="ghost" size="icon-xs" aria-label={t("runs.settings.edit", { name: configuration.name })} title={t("runs.settings.edit", { name: configuration.name })} onClick={onEdit}>
        <Pencil aria-hidden />
      </Button>
      {configuration.saved &&
        (detected ? (
          <Button variant="ghost" size="icon-xs" aria-label={t("runs.settings.restore", { name: configuration.name })} title={t("runs.settings.restore", { name: configuration.name })} onClick={remove}>
            <RotateCcw aria-hidden />
          </Button>
        ) : (
          <Button variant="ghost" size="icon-xs" aria-label={t("runs.settings.delete", { name: configuration.name })} title={t("runs.settings.delete", { name: configuration.name })} onClick={remove}>
            <Trash2 aria-hidden />
          </Button>
        ))}
    </li>
  );
}

/**
 * Project settings → Run: the project's run configurations as the current context's worktree has
 * them (the project's root otherwise): detected ones (change one to make it yours; undo the change
 * to get it back) and the user's own (add, edit, delete): name, command, folder, environment, port
 * variable and default, URL pattern.
 */
export function RunSettingsPage({ project, context: workContext }: { project: ProjectView; context: WorkContext | null }) {
  const { t } = useTranslation();
  const context = useRunContextOf(workContext);
  const worktree = context?.projectId === project.id ? context.worktree : project.root;
  const worktreeLabel = useWorktreeLabel(project.id, worktree);
  const listed = useRunsStore((s) => s.configurations[configurationsKey(project.id, worktree)]);
  const [editing, setEditing] = useState<RunConfigurationForm | null>(null);
  const [error, setError] = useState<RunSettingsMessage | null>(null);

  useEffect(() => {
    void useRunsStore.getState().loadConfigurations(project.id, worktree);
  }, [project.id, worktree]);

  const configurations = listed?.items ?? NO_CONFIGURATIONS;
  return (
    <section aria-label={t("runs.settings.title")} className="grid gap-4">
      <div className="grid gap-1">
        <h3 className="text-sm font-medium">{t("runs.settings.title")}</h3>
        <p className="text-sm text-muted-foreground">{t("runs.settings.description")}</p>
        <p className="font-mono text-[11px] text-muted-foreground" title={worktree}>
          {t("runs.settings.worktree", { worktree: worktreeLabel })}
        </p>
      </div>
      {configurations.length === 0 ? (
        <p role="status" className="text-xs text-muted-foreground">
          {listed === undefined || listed.state === "loading"
            ? t("runs.settings.loading")
            : listed.state === "failed"
              ? t("runs.settings.failed")
              : t("runs.settings.empty")}
        </p>
      ) : (
        <ul aria-label={t("runs.settings.title")} className="grid gap-1.5">
          {configurations.map((configuration) => (
            <ConfigurationRow
              key={configuration.key}
              configuration={configuration}
              onEdit={() => {
                setEditing(formOfConfiguration(configuration));
              }}
              onError={setError}
            />
          ))}
        </ul>
      )}
      <MessageAlert message={error} />
      {editing ? (
        <ConfigurationEditor
          key={editing.key ?? "new"}
          projectId={project.id}
          initial={editing}
          onDone={() => {
            setEditing(null);
          }}
        />
      ) : (
        <Button
          variant="outline"
          size="sm"
          className="justify-self-start"
          onClick={() => {
            setEditing(emptyRunForm());
          }}
        >
          <Plus aria-hidden />
          {t("runs.settings.add")}
        </Button>
      )}
    </section>
  );
}
