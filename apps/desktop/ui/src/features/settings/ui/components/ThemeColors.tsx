import { X } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { TerminalTheme } from "@/features/settings/domain/types";
import { APP_THEME, paletteColor } from "@/features/terminals";
import { Button } from "@/shared/ui/atoms/button";

const NAMED_COLORS = [
  "background",
  "foreground",
  "cursor",
  "cursorAccent",
  "selectionBackground",
  "selectionForeground",
] as const;
type NamedColor = (typeof NAMED_COLORS)[number];

/** What a named color shows when the theme has none: the app's own. */
function appColor(name: NamedColor): string {
  if (name === "selectionForeground") return APP_THEME.foreground;
  return APP_THEME[name];
}

/** `#rrggbb` for a color input (it takes no alpha). */
const opaque = (color: string) => color.slice(0, 7);

interface ThemeColorsProps {
  theme: TerminalTheme;
  /** Every change, as it happens (the colors are saved by the caller). */
  onChange: (theme: TerminalTheme) => void;
}

/** The terminal's own colors and its 16-color palette, editable; a color left out is the app's. */
export function ThemeColors({ theme, onChange }: ThemeColorsProps) {
  const { t } = useTranslation();
  return (
    <div className="grid gap-3">
      <p className="text-xs text-muted-foreground">{t("settings.terminal.themeName", { name: theme.name })}</p>
      <div className="grid grid-cols-3 gap-x-4 gap-y-2">
        {NAMED_COLORS.map((name) => {
          const label = t(`settings.terminal.colorNames.${name}`);
          const own = theme[name];
          return (
            <div key={name} className="flex items-center gap-2">
              <input
                type="color"
                aria-label={label}
                value={opaque(own ?? appColor(name))}
                onChange={(event) => {
                  onChange({ ...theme, [name]: event.target.value });
                }}
                className="h-6 w-8 shrink-0 cursor-pointer rounded border border-border bg-transparent"
              />
              <span className="min-w-0 flex-1 truncate text-xs">{label}</span>
              {own !== null && (
                <Button
                  type="button"
                  variant="ghost"
                  size="icon-xs"
                  aria-label={t("settings.terminal.appColor", { name: label })}
                  title={t("settings.terminal.appColor", { name: label })}
                  onClick={() => {
                    onChange({ ...theme, [name]: null });
                  }}
                >
                  <X aria-hidden />
                </Button>
              )}
            </div>
          );
        })}
      </div>
      <fieldset className="grid gap-1.5">
        <legend className="mb-1.5 text-xs font-medium">{t("settings.terminal.palette")}</legend>
        <div className="grid grid-cols-8 gap-1.5">
          {Array.from({ length: 16 }, (_, index) => (
            <input
              key={index}
              type="color"
              aria-label={t("settings.terminal.paletteColor", { index })}
              title={t("settings.terminal.paletteColor", { index })}
              value={opaque(paletteColor(theme, index))}
              onChange={(event) => {
                onChange({ ...theme, palette: { ...theme.palette, [index]: event.target.value } });
              }}
              className="h-6 w-full cursor-pointer rounded border border-border bg-transparent"
            />
          ))}
        </div>
      </fieldset>
    </div>
  );
}
