import { Pencil, RotateCcw } from "lucide-react";
import { useEffect, useState, type SyntheticEvent } from "react";
import { useTranslation } from "react-i18next";
import type { LanguageServerCommand, LanguageServerDefault } from "@/features/settings/domain/types";
import { useAppSettingsStore } from "@/features/settings/ui/stores/appSettingsStore";
import { Button } from "@/shared/ui/atoms/button";
import { Input } from "@/shared/ui/atoms/input";
import { FormField } from "@/shared/ui/molecules/form-field";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";
import { useSettingsSave } from "../hooks/useSettingsSave";

type Overrides = Readonly<Partial<Record<string, LanguageServerCommand>>>;

const commandLine = (server: { command: string; args?: readonly string[] }) =>
  [server.command, ...(server.args ?? [])].join(" ");

function ServerForm({
  language,
  initial,
  onDone,
}: {
  language: string;
  initial: { command: string; args?: readonly string[] };
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const save = useSettingsSave();
  const [command, setCommand] = useState(initial.command);
  const [args, setArgs] = useState((initial.args ?? []).join(" "));
  const [error, setError] = useState<string | null>(null);

  const submit = (event: SyntheticEvent) => {
    event.preventDefault();
    const server = { command: command.trim(), args: args.split(/\s+/).filter(Boolean) };
    void save({ languageServers: { set: { [language]: server } } }).then((refused) => {
      if (refused) setError(refused);
      else onDone();
    });
  };

  return (
    <form onSubmit={submit} className="grid gap-2 rounded-md border border-border bg-muted/30 p-2">
      <div className="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] gap-2">
        <FormField label={t("settings.languageServers.command")} hint={t("settings.languageServers.commandHint")} error={error}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              aria-invalid={error !== null || undefined}
              value={command}
              spellCheck={false}
              onChange={(event) => {
                setCommand(event.target.value);
              }}
              className="h-8 font-mono"
            />
          )}
        </FormField>
        <FormField label={t("settings.languageServers.args")} hint={t("settings.languageServers.argsHint")}>
          {({ id, describedBy }) => (
            <Input
              id={id}
              aria-describedby={describedBy}
              value={args}
              spellCheck={false}
              onChange={(event) => {
                setArgs(event.target.value);
              }}
              className="h-8 font-mono"
            />
          )}
        </FormField>
      </div>
      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" size="xs" onClick={onDone}>
          {t("settings.languageServers.cancel")}
        </Button>
        <Button type="submit" size="xs">
          {t("settings.languageServers.save")}
        </Button>
      </div>
    </form>
  );
}

function LanguageRow({
  language,
  builtIn,
  custom,
}: {
  language: string;
  builtIn: LanguageServerDefault | undefined;
  custom: LanguageServerCommand | undefined;
}) {
  const { t } = useTranslation();
  const save = useSettingsSave();
  const [editing, setEditing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  return (
    <li aria-label={language} className="grid gap-1.5 px-2 py-2">
      <div className="flex items-start gap-2">
        <span className="w-28 shrink-0 pt-0.5 font-mono text-sm">{language}</span>
        <div className="grid min-w-0 flex-1 gap-0.5 text-xs">
          {custom && (
            <span className="truncate font-mono text-foreground">
              {t("settings.languageServers.custom", { command: commandLine(custom) })}
            </span>
          )}
          {builtIn && (
            <span className={custom ? "truncate font-mono text-muted-foreground line-through" : "truncate font-mono"}>
              {t("settings.languageServers.builtIn", { command: commandLine(builtIn) })}
            </span>
          )}
          {builtIn?.installHint && !custom && (
            <span className="truncate text-muted-foreground">
              {t("settings.languageServers.installHint", { command: builtIn.installHint })}
            </span>
          )}
        </div>
        <Button
          type="button"
          variant="ghost"
          size="icon-xs"
          aria-label={t("settings.languageServers.edit", { language })}
          title={t("settings.languageServers.edit", { language })}
          onClick={() => {
            setEditing(true);
          }}
        >
          <Pencil aria-hidden />
        </Button>
        <Button
          type="button"
          variant="ghost"
          size="icon-xs"
          disabled={!custom || !builtIn}
          aria-label={t("settings.languageServers.reset", { language })}
          title={t("settings.languageServers.reset", { language })}
          onClick={() => {
            void save({ languageServers: { reset: [language] } }).then(setError);
          }}
        >
          <RotateCcw aria-hidden />
        </Button>
      </div>
      {editing && (
        <ServerForm
          language={language}
          initial={custom ?? builtIn ?? { command: "" }}
          onDone={() => {
            setEditing(false);
          }}
        />
      )}
      {error && (
        <p role="alert" className="text-xs text-destructive">
          {error}
        </p>
      )}
    </li>
  );
}

/** Settings → Language servers: each language's built-in server and the user's own command, if any. */
export function LanguageServersPage({ servers }: { servers: Overrides }) {
  const { t } = useTranslation();
  const defaults = useAppSettingsStore((s) => s.languageDefaults);
  useEffect(() => {
    void useAppSettingsStore.getState().loadLanguageDefaults();
  }, []);

  const languages = [...new Set([...Object.keys(defaults ?? {}), ...Object.keys(servers)])].sort();
  return (
    <div className="grid gap-3">
      <p className="text-xs text-muted-foreground">{t("settings.languageServers.description")}</p>
      {defaults === null && <PanelStatus state="loading">{t("settings.languageServers.loading")}</PanelStatus>}
      <ul aria-label={t("settings.sections.languageServers")} className="divide-y divide-border/60 rounded-md border border-border">
        {languages.map((language) => (
          <LanguageRow key={language} language={language} builtIn={defaults?.[language]} custom={servers[language]} />
        ))}
      </ul>
    </div>
  );
}
