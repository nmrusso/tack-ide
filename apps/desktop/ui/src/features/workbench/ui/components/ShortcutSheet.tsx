import { useState } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/shared/ui/atoms/dialog";
import { Input } from "@/shared/ui/atoms/input";
import { ShortcutKeys, shortcutLabel, useShortcutGroups, useShortcutHandler } from "@/shared/shortcuts";

function SheetBody() {
  const { t } = useTranslation();
  const [query, setQuery] = useState("");
  const groups = useShortcutGroups(query);

  return (
    <>
      <Input
        type="search"
        autoFocus
        aria-label={t("shortcuts.sheet.search")}
        placeholder={t("shortcuts.sheet.search")}
        value={query}
        onChange={(event) => {
          setQuery(event.target.value);
        }}
        className="h-8"
      />
      <div className="grid max-h-[60vh] gap-4 overflow-auto pr-1 sm:grid-cols-2">
        {groups.length === 0 && <p className="text-sm text-muted-foreground">{t("shortcuts.sheet.noResults")}</p>}
        {groups.map((group) => (
          <section key={group.scope} aria-label={t(`shortcuts.scopes.${group.scope}`)} className="grid content-start gap-1">
            <h3 className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">
              {t(`shortcuts.scopes.${group.scope}`)}
            </h3>
            <ul className="grid gap-0.5">
              {group.shortcuts.map((shortcut) => (
                <li key={shortcut.id} className="flex items-center justify-between gap-3 py-0.5 text-sm">
                  <span className="min-w-0 truncate">{shortcutLabel(t, shortcut)}</span>
                  <ShortcutKeys shortcut={shortcut.id} />
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>
    </>
  );
}

/**
 * The shortcut sheet (`F1`): every action by scope with the keys it answers to now (user changes
 * included), searchable by name or keys. `onClosed`: where the keyboard goes back to.
 */
export function ShortcutSheet({ onClosed }: { onClosed?: () => void }) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  useShortcutHandler("shortcuts.sheet", () => {
    setOpen((current) => !current);
  });
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent
        closeLabel={t("shortcuts.sheet.close")}
        onCloseAutoFocus={(event) => {
          if (!onClosed) return;
          event.preventDefault();
          onClosed();
        }}
        className="sm:max-w-3xl"
      >
        <DialogHeader>
          <DialogTitle>{t("shortcuts.sheet.title")}</DialogTitle>
          <DialogDescription>{t("shortcuts.sheet.description")}</DialogDescription>
        </DialogHeader>
        {open && (
          <DialogBoundary hasTitle>
            <SheetBody />
          </DialogBoundary>
        )}
      </DialogContent>
    </Dialog>
  );
}
