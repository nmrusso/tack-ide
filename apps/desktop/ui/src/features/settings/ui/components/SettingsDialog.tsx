import { useEffect, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { AppSettings } from "@/features/settings/domain/types";
import { useAppSettingsStore } from "@/features/settings/ui/stores/appSettingsStore";
import { useSettingsDialogStore, type SettingsPage } from "@/features/settings/ui/stores/settingsDialogStore";
import { DialogBoundary, useAppearanceStore } from "@/features/layout";
import { useShortcutHandler } from "@/shared/shortcuts";
import { useDialogOverlay } from "@/shared/state/overlays";
import { Button } from "@/shared/ui/atoms/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/shared/ui/atoms/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/ui/atoms/tabs";
import { AppearanceSettingsPage } from "./AppearanceSettingsPage";
import { AssistantSettingsPage } from "./AssistantSettingsPage";
import { GeneralSettingsPage } from "./GeneralSettingsPage";
import { KeyboardSettingsPage } from "./KeyboardSettingsPage";
import { LanguageServersPage } from "./LanguageServersPage";
import { settingsErrorText } from "../../domain/settingsErrorText";
import { TerminalSettingsPage } from "./TerminalSettingsPage";

const SECTIONS = [
  "general",
  "appearance",
  "terminal",
  "keyboard",
  "languageServers",
  "assistant",
] as const satisfies readonly SettingsPage[];

function isSection(value: string): value is SettingsPage {
  return (SECTIONS as readonly string[]).includes(value);
}

/** The reset of a page, and why it failed (if it did). */
function useSectionReset(): { reset: (section: SettingsPage) => void; error: string | null } {
  const { t } = useTranslation();
  const [error, setError] = useState<string | null>(null);
  return {
    error,
    reset: (section) => {
      setError(null);
      // Appearance lives in this machine's local storage, not in the backend.
      if (section === "appearance") {
        useAppearanceStore.getState().reset();
        return;
      }
      void useAppSettingsStore
        .getState()
        .reset(section)
        .then((failure) => {
          setError(failure ? settingsErrorText(t, failure) : null);
        });
    },
  };
}

function page(section: SettingsPage, settings: AppSettings, onResetAll: () => void): ReactNode {
  switch (section) {
    case "general":
      return <GeneralSettingsPage general={settings.general} />;
    case "appearance":
      return <AppearanceSettingsPage />;
    case "terminal":
      return <TerminalSettingsPage terminal={settings.terminal} />;
    case "keyboard":
      return <KeyboardSettingsPage keybindings={settings.keybindings} onResetAll={onResetAll} />;
    case "languageServers":
      return <LanguageServersPage servers={settings.languageServers} />;
    case "assistant":
      return <AssistantSettingsPage assistant={settings.assistant} />;
  }
}

function SettingsPages() {
  const { t } = useTranslation();
  const section = useSettingsDialogStore((s) => s.section);
  const settings = useAppSettingsStore((s) => s.settings);
  const loadError = useAppSettingsStore((s) => s.loadError);
  const { reset, error } = useSectionReset();

  useEffect(() => {
    if (!useAppSettingsStore.getState().settings) void useAppSettingsStore.getState().load();
  }, []);

  return (
    <Tabs
      orientation="vertical"
      value={section}
      onValueChange={(value) => {
        if (isSection(value)) useSettingsDialogStore.getState().setSection(value);
      }}
      className="min-h-0 flex-row gap-0"
    >
      <TabsList
        variant="line"
        aria-label={t("settings.dialog.sections")}
        className="w-48 shrink-0 items-stretch border-r border-border p-2"
      >
        {SECTIONS.map((value) => (
          <TabsTrigger key={value} value={value} className="flex-none justify-start px-3 py-1.5">
            {t(`settings.sections.${value}`)}
          </TabsTrigger>
        ))}
      </TabsList>
      <div className="min-h-0 min-w-0 flex-1 overflow-auto px-6 py-4">
        {!settings && (
          <p role={loadError ? "alert" : undefined} className="text-sm text-muted-foreground">
            {loadError ? t("settings.errors.loadFailed") : t("settings.dialog.loading")}
          </p>
        )}
        {settings && (
          <>
            {section !== "keyboard" && (
              <div className="mb-4 flex items-center justify-between gap-2">
                <h3 className="text-base font-semibold">{t(`settings.sections.${section}`)}</h3>
                <Button
                  type="button"
                  variant="outline"
                  size="xs"
                  onClick={() => {
                    reset(section);
                  }}
                >
                  {t("settings.dialog.reset")}
                </Button>
              </div>
            )}
            {error && (
              <p role="alert" className="mb-3 text-xs text-destructive">
                {error}
              </p>
            )}
            {SECTIONS.map((value) => (
              <TabsContent key={value} value={value}>
                {page(value, settings, () => {
                  reset("keyboard");
                })}
              </TabsContent>
            ))}
          </>
        )}
      </div>
    </Tabs>
  );
}

/**
 * Settings (`Ctrl+Shift+,`, or the status bar's gear): General, Appearance, Terminal, Keyboard,
 * Language servers and Assistant, saved as they change. `onClosed`: where the keyboard goes when it closes (the active
 * terminal).
 */
export function SettingsDialog({ onClosed }: { onClosed?: () => void }) {
  const { t } = useTranslation();
  const open = useSettingsDialogStore((s) => s.open);
  useDialogOverlay("settings", open);

  useShortcutHandler("settings.open", () => {
    useSettingsDialogStore.getState().show();
  });

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (next) useSettingsDialogStore.getState().show();
        else useSettingsDialogStore.getState().close();
      }}
    >
      <DialogContent
        closeLabel={t("settings.dialog.close")}
        onEscapeKeyDown={(event) => {
          // While a shortcut is being recorded, Esc is a key to record, not "close".
          if (useSettingsDialogStore.getState().recording) event.preventDefault();
        }}
        onCloseAutoFocus={(event) => {
          if (!onClosed) return;
          event.preventDefault();
          onClosed();
        }}
        className="flex h-[min(46rem,88vh)] flex-col gap-0 p-0 sm:max-w-4xl"
      >
        <DialogHeader className="border-b border-border px-6 py-4">
          <DialogTitle>{t("settings.dialog.title")}</DialogTitle>
          <DialogDescription>{t("settings.dialog.description")}</DialogDescription>
        </DialogHeader>
        {open && (
          <DialogBoundary hasTitle>
            <SettingsPages />
          </DialogBoundary>
        )}
      </DialogContent>
    </Dialog>
  );
}
