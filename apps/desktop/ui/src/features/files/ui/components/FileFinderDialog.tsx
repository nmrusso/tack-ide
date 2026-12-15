import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import type { FileMatchView } from "@/bindings";
import { findFilesByName } from "../actions/findFiles";
import { openFile } from "@/features/files/ui/stores/editorStore";
import { useReturnFocus } from "@/shared/hooks/useReturnFocus";
import { useDialogOverlay } from "@/shared/state/overlays";
import { KeyHint, useShortcutHandler } from "@/shared/shortcuts";
import { CommandItem } from "@/shared/ui/atoms/command-item";
import { CommandDialog } from "@/shared/ui/organisms/command-dialog";
import { FileIcon } from "./icons/FileIcon";

/** Typing settles for this long before the backend is asked. */
const SEARCH_DEBOUNCE_MS = 80;

interface FileFinderDialogProps {
  /** Where to search; `null` disables the finder (no project). */
  root: string | null;
  /** A file was chosen. Defaults to opening it in the editor with the focus. */
  onOpenFile?: (path: string) => void;
}

/**
 * `Ctrl+Shift+P`: find a file by name under the root (fuzzy, best first, same hidden/ignored
 * toggles as the tree). Arrows move, `Enter` opens, `Esc` closes.
 */
export function FileFinderDialog({ root, onOpenFile }: FileFinderDialogProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  /** The matches and the query they answer (so "no results" never shows for a query still in flight). */
  const [found, setFound] = useState<{ query: string; matches: FileMatchView[] }>({ query: "", matches: [] });
  // While typing, the previous matches stay until the new ones arrive; an empty query shows none.
  const results = query.trim() ? found.matches : [];
  // The chosen file's editor takes the keyboard; otherwise it goes back where it was.
  const returnFocus = useReturnFocus(open);
  // A sidebar menu closing meanwhile leaves it the keyboard.
  useDialogOverlay("file-finder", open);

  useShortcutHandler(
    "files.findByName",
    () => {
      setOpen(true);
    },
    { enabled: root !== null },
  );

  useEffect(() => {
    const wanted = query.trim();
    if (!open || !root || !wanted) return;
    let cancelled = false;
    const timer = setTimeout(() => {
      findFilesByName(root, wanted).then(
        (matches) => {
          if (cancelled) return;
          setFound({ query: wanted, matches });
        },
        (error: unknown) => {
          console.warn("cannot find files", error);
        },
      );
    }, SEARCH_DEBOUNCE_MS);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [open, root, query]);

  const close = () => {
    setOpen(false);
    setQuery("");
    setFound({ query: "", matches: [] });
  };

  const choose = (match: FileMatchView) => {
    if (!root) return;
    returnFocus.forget();
    close();
    if (onOpenFile) onOpenFile(match.path);
    else void openFile(root, match.path, { focus: true });
  };

  const noResults = query.trim() !== "" && found.query === query.trim() && results.length === 0;

  return (
    <CommandDialog
      open={open}
      onOpenChange={(next) => {
        if (next) setOpen(true);
        else close();
      }}
      title={t("files.finder.title")}
      placeholder={t("files.finder.placeholder")}
      listLabel={t("files.finder.results")}
      hint={<KeyHint shortcut="files.findByName" />}
      empty={noResults ? t("files.finder.noResults") : undefined}
      shouldFilter={false}
      search={query}
      onSearchChange={setQuery}
      onCloseAutoFocus={returnFocus.onCloseAutoFocus}
    >
      <DialogBoundary hasTitle resetKeys={[found]}>
        {results.map((match) => (
          <CommandItem
            key={match.path}
            value={match.path}
            keywords={[]}
            icon={<FileIcon name={match.name} kind="file" />}
            onRun={() => {
              choose(match);
            }}
          >
            <span className="shrink-0">{match.name}</span>
            <span className="truncate text-xs text-muted-foreground">{match.relativePath}</span>
          </CommandItem>
        ))}
      </DialogBoundary>
    </CommandDialog>
  );
}
