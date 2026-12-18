import { AlertTriangle } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import { useSettingsDialogStore } from "@/features/settings/ui/stores/settingsDialogStore";
import {
  bindingConflicts,
  defaultBindings,
  formatKeyCombo,
  getShortcut,
  isTerminalSafeBinding,
  keyComboFromEvent,
  keyComboParts,
  keyPlatform,
  sameKeyCombo,
  shortcutLabel,
  type KeyCombo,
  type Shortcut,
} from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { Kbd } from "@/shared/ui/atoms/kbd";
import { useSettingsSave } from "../hooks/useSettingsSave";
import { formatList } from "@/shared/lib/list";

/** Plain `Tab` / `Shift+Tab` move the focus (to Save, Cancel); every other key is recorded. */
function movesFocus(event: KeyboardEvent): boolean {
  return event.key === "Tab" && !event.ctrlKey && !event.altKey && !event.metaKey;
}

/** The change that binds `shortcut` to `combo`: its default back (no override) or an override; conflicts unbound. */
function bindingPatch(shortcut: Shortcut, combo: KeyCombo, conflicts: readonly string[]) {
  const set: Record<string, string | null> = Object.fromEntries(conflicts.map((id) => [id, null]));
  const [onlyDefault, ...more] = defaultBindings(shortcut.id);
  const isDefault = onlyDefault !== undefined && more.length === 0 && sameKeyCombo(onlyDefault, combo);
  if (isDefault) return { keybindings: { reset: [shortcut.id], set } };
  return { keybindings: { set: { ...set, [shortcut.id]: formatKeyCombo(combo) } } };
}

interface KeybindingRecorderProps {
  shortcut: Shortcut;
  onDone: () => void;
}

/**
 * Records a key combination for an action: shows what was pressed, the actions of the same scope
 * that already use it (saving unbinds them there) and, for a global action, whether it breaks the
 * terminal rule. Saved only on confirmation.
 */
export function KeybindingRecorder({ shortcut, onDone }: KeybindingRecorderProps) {
  const { t, i18n } = useTranslation();
  const save = useSettingsSave();
  const captureRef = useRef<HTMLDivElement>(null);
  const [combo, setCombo] = useState<KeyCombo | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const label = shortcutLabel(t, shortcut);

  useEffect(() => {
    captureRef.current?.focus();
    useSettingsDialogStore.getState().setRecording(true);
    return () => {
      useSettingsDialogStore.getState().setRecording(false);
    };
  }, []);

  const conflicts = combo ? bindingConflicts(shortcut.id, combo) : [];
  const breaksTerminalRule = combo !== null && shortcut.scope === "global" && !isTerminalSafeBinding(combo);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (movesFocus(event)) return;
    // The key is the recorder's: no app shortcut, no dialog close.
    event.preventDefault();
    event.stopPropagation();
    const pressed = keyComboFromEvent(event.nativeEvent);
    if (pressed) {
      setCombo(pressed);
      setError(null);
    }
  };

  const confirm = () => {
    if (!combo || saving) return;
    setSaving(true);
    void save(bindingPatch(shortcut, combo, conflicts)).then((refused) => {
      setSaving(false);
      if (refused) setError(refused);
      else onDone();
    });
  };

  return (
    <div className="grid gap-2 rounded-md border border-ring/60 bg-muted/40 p-2">
      <div
        ref={captureRef}
        role="textbox"
        tabIndex={0}
        aria-label={t("settings.keyboard.recording", { action: label })}
        aria-describedby={undefined}
        onKeyDown={onKeyDown}
        className="flex h-8 items-center gap-1 rounded-md border border-input bg-background px-2 text-xs outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
      >
        {combo ? (
          keyComboParts(combo).map((part) => (
            <Kbd key={part} tone="inherit">
              {part}
            </Kbd>
          ))
        ) : (
          <span className="text-muted-foreground">{t("settings.keyboard.recordingHint")}</span>
        )}
      </div>
      {conflicts.length > 0 && (
        <p role="alert" className="flex items-start gap-1.5 text-xs text-warning">
          <AlertTriangle aria-hidden className="mt-0.5 size-3.5 shrink-0" />
          {t("settings.keyboard.conflict", {
            actions: formatList(
              conflicts.map((id) => shortcutLabel(t, getShortcut(id))),
              i18n.language,
            ),
          })}
        </p>
      )}
      {breaksTerminalRule && (
        <p role="alert" className="flex items-start gap-1.5 text-xs text-warning">
          <AlertTriangle aria-hidden className="mt-0.5 size-3.5 shrink-0" />
          {t(keyPlatform() === "mac" ? "settings.keyboard.terminalRuleMac" : "settings.keyboard.terminalRule")}
        </p>
      )}
      {error && (
        <p role="alert" className="text-xs text-destructive">
          {error}
        </p>
      )}
      <div className="flex justify-end gap-2">
        <Button type="button" variant="outline" size="xs" onClick={onDone}>
          {t("settings.keyboard.cancel")}
        </Button>
        <Button type="button" size="xs" disabled={!combo || saving} onClick={confirm}>
          {conflicts.length > 0 ? t("settings.keyboard.reassign") : t("settings.keyboard.save")}
        </Button>
      </div>
    </div>
  );
}
