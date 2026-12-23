import { Eye, EyeOff, FilePlus, FolderPlus, GitCompareArrows, ListFilter, ListX } from "lucide-react";
import { useTranslation } from "react-i18next";
import { baseName } from "@/shared/lib/paths";
import { useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { useFileTreeStore } from "../stores/fileTreeStore";

interface FileTreeToolbarProps {
  root: string;
  /** New file / New folder, next to the selected entry. */
  onCreate: (mode: "newFile" | "newFolder") => void;
}

/** The tree's header: the root's name, New file, New folder, the hidden / ignored toggles and Only changes. */
export function FileTreeToolbar({ root, onCreate }: FileTreeToolbarProps) {
  const { t } = useTranslation();
  const newFileTitle = useShortcutTitle(t("files.menu.newFile"), "files.newFile");
  const newFolderTitle = useShortcutTitle(t("files.menu.newFolder"), "files.newFolder");
  const showHidden = useFileTreeStore((s) => s.showHidden);
  const showIgnored = useFileTreeStore((s) => s.showIgnored);
  const onlyChanges = useFileTreeStore((s) => s.onlyChanges);
  const store = useFileTreeStore.getState;

  const visibilityButton = (
    show: boolean,
    toggle: (show: boolean) => Promise<void>,
    labels: { show: string; hide: string },
    icons: { shown: typeof Eye; hidden: typeof Eye },
  ) => {
    const Icon = show ? icons.shown : icons.hidden;
    const label = show ? labels.hide : labels.show;
    return (
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={label}
        aria-pressed={show}
        title={label}
        // Changed files are shown whatever they are: these two do not apply meanwhile.
        disabled={onlyChanges}
        onClick={() => void toggle(!show)}
      >
        <Icon aria-hidden />
      </Button>
    );
  };

  return (
    <div className="flex items-center gap-0.5 px-1 pb-1">
      <h2
        className="min-w-0 flex-1 truncate text-xs font-semibold tracking-wide text-muted-foreground uppercase"
        title={root}
      >
        {baseName(root) || root}
      </h2>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={t("files.menu.newFile")}
        title={newFileTitle}
        onClick={() => {
          onCreate("newFile");
        }}
      >
        <FilePlus aria-hidden />
      </Button>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={t("files.menu.newFolder")}
        title={newFolderTitle}
        onClick={() => {
          onCreate("newFolder");
        }}
      >
        <FolderPlus aria-hidden />
      </Button>
      {visibilityButton(
        showHidden,
        store().setShowHidden,
        { show: t("files.tree.showHidden"), hide: t("files.tree.hideHidden") },
        { shown: Eye, hidden: EyeOff },
      )}
      {visibilityButton(
        showIgnored,
        store().setShowIgnored,
        { show: t("files.tree.showIgnored"), hide: t("files.tree.hideIgnored") },
        { shown: ListFilter, hidden: ListX },
      )}
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={t("files.tree.onlyChanges")}
        aria-pressed={onlyChanges}
        title={onlyChanges ? t("files.tree.showAll") : t("files.tree.showOnlyChanges")}
        className="aria-pressed:bg-accent aria-pressed:text-accent-foreground"
        onClick={() => {
          store().setOnlyChanges(!onlyChanges);
        }}
      >
        <GitCompareArrows aria-hidden />
      </Button>
    </div>
  );
}
