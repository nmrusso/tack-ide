import { Pencil, RotateCcw, X } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { effectiveBindings, ShortcutKeys, shortcutLabel, useShortcutGroups, type Shortcut } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { Input } from "@/shared/ui/atoms/input";
import { KeybindingRecorder } from "./KeybindingRecorder";
import { KeybindingsTransfer } from "./KeybindingsTransfer";
import { useSettingsSave } from "../hooks/useSettingsSave";

type Overrides = Readonly<Partial<Record<string, string | null>>>;

function KeybindingRow({ shortcut, modified }: { shortcut: Shortcut; modified: boolean }) {
  const { t } = useTranslation();
  const save = useSettingsSave();
  const [recording, setRecording] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const label = shortcutLabel(t, shortcut);
  const bound = effectiveBindings(shortcut.id).length > 0;

  const change = (patch: Parameters<typeof save>[0]) => {
    void save(patch).then(setError);
  };

  return (
    <li aria-label={label} className="grid gap-1 px-2 py-1.5 hover:bg-accent/40">
      <div className="flex items-center gap-2">
        <span className="min-w-0 flex-1 truncate text-sm">{label}</span>
        {modified && (
          <span className="rounded bg-sky-500/15 px-1.5 text-[0.65rem] font-medium text-sky-400">
            {t("settings.keyboard.modified")}
          </span>
        )}
        <span className="w-36 shrink-0 text-right">
          <ShortcutKeys shortcut={shortcut.id} />
        </span>
        <span className="flex shrink-0 gap-0.5">
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            aria-label={t("settings.keyboard.change", { action: label })}
            title={t("settings.keyboard.change", { action: label })}
            onClick={() => {
              setRecording(true);
            }}
          >
            <Pencil aria-hidden />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            disabled={!bound}
            aria-label={t("settings.keyboard.unbind", { action: label })}
            title={t("settings.keyboard.unbind", { action: label })}
            onClick={() => {
              change({ keybindings: { set: { [shortcut.id]: null } } });
            }}
          >
            <X aria-hidden />
          </Button>
          <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            disabled={!modified}
            aria-label={t("settings.keyboard.reset", { action: label })}
            title={t("settings.keyboard.reset", { action: label })}
            onClick={() => {
              change({ keybindings: { reset: [shortcut.id] } });
            }}
          >
            <RotateCcw aria-hidden />
          </Button>
        </span>
      </div>
      {recording && (
        <KeybindingRecorder
          shortcut={shortcut}
          onDone={() => {
            setRecording(false);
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

/**
 * Settings → Keyboard: every action by scope with its effective keys; change (record), unbind or
 * reset one, reset all, and export/import the changes as JSON.
 */
export function KeyboardSettingsPage({ keybindings, onResetAll }: { keybindings: Overrides; onResetAll: () => void }) {
  const { t } = useTranslation();
  const [filter, setFilter] = useState("");
  const groups = useShortcutGroups(filter);

  return (
    <div className="grid gap-3">
      <p className="text-xs text-muted-foreground">{t("settings.keyboard.description")}</p>
      <div className="flex items-center gap-2">
        <Input
          type="search"
          aria-label={t("settings.keyboard.filter")}
          placeholder={t("settings.keyboard.filter")}
          value={filter}
          onChange={(event) => {
            setFilter(event.target.value);
          }}
          className="h-8 flex-1"
        />
        <KeybindingsTransfer keybindings={keybindings} />
        <Button type="button" variant="outline" size="sm" onClick={onResetAll}>
          {t("settings.keyboard.resetAll")}
        </Button>
      </div>
      {groups.length === 0 && <p className="text-sm text-muted-foreground">{t("settings.keyboard.noMatches")}</p>}
      {groups.map((group) => (
        <section key={group.scope} aria-label={t(`shortcuts.scopes.${group.scope}`)} className="grid gap-1">
          <h3 className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">
            {t(`shortcuts.scopes.${group.scope}`)}
          </h3>
          <ul className="divide-y divide-border/60 rounded-md border border-border">
            {group.shortcuts.map((shortcut) => (
              <KeybindingRow key={shortcut.id} shortcut={shortcut} modified={shortcut.id in keybindings} />
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
