import { useEffect, useId, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { TerminalSettings, TerminalTheme } from "@/features/settings/domain/types";
import { useFieldErrors } from "@/shared/hooks/useFieldErrors";
import { Checkbox } from "@/shared/ui/atoms/checkbox";
import { Label } from "@/shared/ui/atoms/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/ui/atoms/select";
import { FormField } from "@/shared/ui/molecules/form-field";
import { TerminalPreview } from "@/features/terminals";
import { CommitInput } from "./CommitInput";
import { ThemeColors } from "./ThemeColors";
import { parseNumber, parseWholeNumber } from "../../domain/numberInput";
import { useSettingsSave } from "../hooks/useSettingsSave";

const CURSOR_STYLES = ["block", "bar", "underline"] as const satisfies readonly TerminalSettings["cursorStyle"][];
const FONT_SIZE = { min: 6, max: 72 };
/** Color pickers fire on every move: the colors are saved once they settle. */
const COLOR_SAVE_DELAY_MS = 300;

/** Saves the theme once the color pickers settle (and right away if the page goes first). */
function useThemeSaver(onResult: (error: string | null) => void): (theme: TerminalTheme) => void {
  const save = useSettingsSave();
  const pending = useRef<{ theme: TerminalTheme; timer: ReturnType<typeof setTimeout> } | null>(null);
  const latest = useRef({ save, onResult });
  useEffect(() => {
    latest.current = { save, onResult };
  });
  useEffect(
    () => () => {
      const unsaved = pending.current;
      if (!unsaved) return;
      clearTimeout(unsaved.timer);
      void latest.current.save({ terminal: { theme: unsaved.theme } });
    },
    [],
  );
  return (theme) => {
    if (pending.current) clearTimeout(pending.current.timer);
    const timer = setTimeout(() => {
      pending.current = null;
      void latest.current.save({ terminal: { theme } }).then((error) => {
        latest.current.onResult(error);
      });
    }, COLOR_SAVE_DELAY_MS);
    pending.current = { theme, timer };
  };
}

/**
 * Settings → Terminal: font, cursor, scrollback and colors, with a live sample terminal. Every saved
 * change reaches every open terminal at once (`settings-changed`); the sample follows the draft.
 */
export function TerminalSettingsPage({ terminal }: { terminal: TerminalSettings }) {
  const { t } = useTranslation();
  const save = useSettingsSave();
  // Unsaved changes the sample shows, on top of what was saved: a new saved value (a commit,
  // another window, a reset) drops them.
  const [edits, setEdits] = useState<{ base: TerminalSettings; change: Partial<TerminalSettings> }>({
    base: terminal,
    change: {},
  });
  const edit = (change: Partial<TerminalSettings>) => {
    setEdits((current) => ({
      base: terminal,
      change: { ...(current.base === terminal ? current.change : {}), ...change },
    }));
  };
  const blinkId = useId();
  const { errors, setError } = useFieldErrors<"fontFamily" | "fontSize" | "cursor" | "scrollback" | "theme">();
  const preview = useMemo(
    () => (edits.base === terminal ? { ...terminal, ...edits.change } : terminal),
    [terminal, edits],
  );
  const saveTheme = useThemeSaver(setError("theme"));

  return (
    <div className="grid gap-5">
      <div className="grid gap-1.5">
        <span className="text-sm font-medium">{t("settings.terminal.preview")}</span>
        <TerminalPreview
          appearance={preview}
          sample={t("settings.terminal.previewSample")}
          label={t("settings.terminal.preview")}
        />
      </div>

      <div className="grid grid-cols-[minmax(0,1fr)_10rem] gap-4">
        <FormField label={t("settings.terminal.fontFamily")} hint={t("settings.terminal.fontFamilyHint")} error={errors.fontFamily}>
          {({ id, describedBy }) => (
            <CommitInput
              id={id}
              describedBy={describedBy}
              value={terminal.fontFamily}
              invalid={errors.fontFamily !== undefined}
              className="font-mono"
              onResult={setError("fontFamily")}
              onDraft={(text) => {
                edit({ fontFamily: text.trim() || terminal.fontFamily });
              }}
              onCommit={(text) => save({ terminal: { fontFamily: text.trim() } })}
            />
          )}
        </FormField>
        <FormField label={t("settings.terminal.fontSize")} hint={t("settings.terminal.fontSizeHint")} error={errors.fontSize}>
          {({ id, describedBy }) => (
            <CommitInput
              id={id}
              describedBy={describedBy}
              value={String(terminal.fontSize)}
              invalid={errors.fontSize !== undefined}
              inputMode="decimal"
              onResult={setError("fontSize")}
              onDraft={(text) => {
                const size = parseNumber(text);
                const usable = size !== null && size >= FONT_SIZE.min && size <= FONT_SIZE.max;
                edit({ fontSize: usable ? size : terminal.fontSize });
              }}
              onCommit={(text) => {
                const size = parseNumber(text);
                if (size === null) return Promise.resolve(t("settings.fieldErrors.notANumber"));
                return save({ terminal: { fontSize: size } });
              }}
            />
          )}
        </FormField>
      </div>

      <div className="grid grid-cols-[10rem_minmax(0,1fr)_10rem] items-start gap-4">
        <FormField label={t("settings.terminal.cursorStyle")} error={errors.cursor}>
          {({ id }) => (
            <Select
              value={terminal.cursorStyle}
              onValueChange={(value) => {
                const style = CURSOR_STYLES.find((candidate) => candidate === value);
                if (style) void save({ terminal: { cursorStyle: style } }).then(setError("cursor"));
              }}
            >
              <SelectTrigger id={id} size="sm">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {CURSOR_STYLES.map((style) => (
                  <SelectItem key={style} value={style}>
                    {t(`settings.terminal.cursorStyles.${style}`)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        </FormField>
        <div className="flex items-center gap-2 pt-7">
          <Checkbox
            id={blinkId}
            checked={terminal.cursorBlink}
            onCheckedChange={(checked) => {
              void save({ terminal: { cursorBlink: checked === true } }).then(setError("cursor"));
            }}
          />
          <Label htmlFor={blinkId}>{t("settings.terminal.cursorBlink")}</Label>
        </div>
        <FormField label={t("settings.terminal.scrollback")} hint={t("settings.terminal.scrollbackHint")} error={errors.scrollback}>
          {({ id, describedBy }) => (
            <CommitInput
              id={id}
              describedBy={describedBy}
              value={String(terminal.scrollback)}
              invalid={errors.scrollback !== undefined}
              inputMode="numeric"
              onResult={setError("scrollback")}
              onCommit={(text) => {
                const lines = parseWholeNumber(text);
                if (lines === null) return Promise.resolve(t("settings.fieldErrors.notANumber"));
                return save({ terminal: { scrollback: lines } });
              }}
            />
          )}
        </FormField>
      </div>

      <section className="grid gap-2">
        <h3 className="text-sm font-medium">{t("settings.terminal.colors")}</h3>
        <ThemeColors
          theme={preview.theme}
          onChange={(theme) => {
            edit({ theme });
            saveTheme(theme);
          }}
        />
        {errors.theme && (
          <p role="alert" className="text-xs text-destructive">
            {errors.theme}
          </p>
        )}
      </section>
    </div>
  );
}
