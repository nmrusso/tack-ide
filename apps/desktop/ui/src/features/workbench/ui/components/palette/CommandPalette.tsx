import { useState } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { SavedForLaterPaletteItems, SessionSetPaletteItems } from "@/features/session-sets";
import { useReturnFocus } from "@/shared/hooks/useReturnFocus";
import { KeyHint, useShortcutHandler } from "@/shared/shortcuts";
import { useDialogOverlay } from "@/shared/state/overlays";
import { CommandDialog } from "@/shared/ui/organisms/command-dialog";
import {
  PaletteActions,
  PaletteCatalog,
  PaletteProjects,
  PaletteRecentFiles,
  PaletteSessions,
  PaletteWorktrees,
  type ChoosePaletteEntry,
} from "./PaletteSectionGroups";
import { usePaletteSections } from "../../hooks/usePaletteSections";

/** What the palette lists, section by section, read while it is open. */
function PaletteItems({ choose }: { choose: ChoosePaletteEntry }) {
  const sections = usePaletteSections();
  return (
    <>
      <PaletteSessions items={sections.sessions} choose={choose} />
      <SavedForLaterPaletteItems choose={choose} />
      <PaletteActions items={sections.actions} choose={choose} />
      <PaletteCatalog items={sections.catalog} sessionId={sections.activeSessionId} choose={choose} />
      <SessionSetPaletteItems choose={choose} />
      <PaletteProjects items={sections.projects} choose={choose} />
      <PaletteWorktrees items={sections.worktrees} choose={choose} />
      <PaletteRecentFiles items={sections.recentFiles} choose={choose} />
    </>
  );
}

/**
 * The command palette (`Ctrl+Shift+K`): actions with their keys, sessions (waiting ones first, each
 * with its subagents under it), the ones saved for later, skills and commands (`Enter` types one into the active session),
 * session sets (save, restore), projects, worktrees and recent files. `Enter` runs the action or
 * jumps there (a session's terminal takes the keyboard; a subagent is selected, as from the
 * sidebar); `Esc` closes it.
 */
export function CommandPalette() {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  // What was chosen takes the keyboard (a terminal, an editor); otherwise it goes back.
  const returnFocus = useReturnFocus(open);
  useDialogOverlay("palette", open);

  useShortcutHandler("palette.open", () => {
    setOpen((current) => !current);
  });

  const choose: ChoosePaletteEntry = (run, { leavesFocus = false } = {}) => {
    if (!leavesFocus) returnFocus.forget();
    setOpen(false);
    run();
  };

  return (
    <CommandDialog
      open={open}
      onOpenChange={setOpen}
      title={t("shortcuts.palette.title")}
      placeholder={t("shortcuts.palette.placeholder")}
      hint={<KeyHint shortcut="palette.open" />}
      empty={t("shortcuts.palette.noResults")}
      loop
      onCloseAutoFocus={returnFocus.onCloseAutoFocus}
    >
      <DialogBoundary hasTitle>
        <PaletteItems choose={choose} />
      </DialogBoundary>
    </CommandDialog>
  );
}
