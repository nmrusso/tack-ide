import { useVirtualizer } from "@tanstack/react-virtual";
import { useId, useMemo, useRef, useState, type DragEvent, type KeyboardEvent, type MouseEvent } from "react";
import { useTranslation } from "react-i18next";
import { ContextMenu } from "radix-ui";
import type { DirectoryEntryView } from "@/bindings";
import { changedRows } from "../../domain/changedRows";
import { displayRows, folderOf, visibleRows } from "../../domain/fileTree";
import { NO_DECORATIONS, type GitDecorations } from "../../domain/treeDecorations";
import { useTreeMenu } from "../hooks/useTreeMenu";
import { useFileTreeStore } from "../stores/fileTreeStore";
import { isInside, parentOf } from "@/shared/lib/paths";
import { cn } from "@/shared/lib/utils";
import { scopedShortcutFor } from "@/shared/shortcuts";
import { ConfirmDeleteDialog } from "./ConfirmDeleteDialog";
import { FileTreeMenu } from "./FileTreeMenu";
import { FileTreeRow, NewEntryRow, ROW_HEIGHT, type RowGit } from "./FileTreeRow";
import { FileTreeToolbar } from "./FileTreeToolbar";

export interface FileTreeCallbacks {
  /** A file was chosen: `focus` when the user wants to type in it (Enter, double click). */
  onOpenFile: (path: string, options: { focus: boolean }) => void;
  /** An entry was renamed or moved (open editors follow it). */
  onPathMoved?: (from: string, to: string) => void;
  /** `Esc` on the tree: back to the terminal. */
  onEscape?: () => void;
}

const claim = (event: KeyboardEvent | MouseEvent) => {
  event.preventDefault();
  event.stopPropagation();
};

interface FileTreeProps extends FileTreeCallbacks {
  root: string;
  /** The git status of the root's worktree: colored names, a dot on folders with changes inside. */
  decorations?: GitDecorations;
}

/** What the tree says when it shows only changes and has no row. */
const NO_CHANGES_TEXT = {
  pending: "files.tree.loading",
  read: "files.tree.noChanges",
  unavailable: "files.tree.changesUnavailable",
} as const satisfies Record<GitDecorations["state"], string>;

/**
 * The virtualized file tree: lazy folders (or, showing only changes, the rows of the git status),
 * inline create/rename, context menu (`useTreeMenu`), drag & drop move and the tree-scoped shortcuts
 * (`F2`, `Del`, `Ctrl+N`, `Ctrl+Shift+N`, `Ctrl+D`), which only apply while the tree has the focus. The
 * tree keeps the focus itself and marks the selected row as active.
 */
export function FileTree({ root, decorations = NO_DECORATIONS, onOpenFile, onPathMoved, onEscape }: FileTreeProps) {
  const { t } = useTranslation();
  const treeId = useId();
  const scrollRef = useRef<HTMLDivElement>(null);
  const children = useFileTreeStore((s) => s.children);
  const expanded = useFileTreeStore((s) => s.expanded);
  const selected = useFileTreeStore((s) => s.selected);
  const rootLoaded = useFileTreeStore((s) => s.root === root && root in s.children);
  const [dropFolder, setDropFolder] = useState<string | null>(null);
  const dragged = useRef<string | null>(null);

  const onlyChanges = useFileTreeStore((s) => s.onlyChanges);
  const changesCollapsed = useFileTreeStore((s) => s.changesCollapsed);
  const rows = useMemo(
    () =>
      onlyChanges ? changedRows(root, decorations, changesCollapsed) : visibleRows({ root, children, expanded }),
    [root, children, expanded, onlyChanges, decorations, changesCollapsed],
  );
  const entryAt = (path: string | null) => rows.find((r) => r.entry.path === path)?.entry ?? null;
  const focusTree = () => {
    scrollRef.current?.focus();
  };
  const menu = useTreeMenu({ root, entryAt, focusTree, onOpenFile, onPathMoved });
  const { editing } = menu;
  const display = useMemo(() => displayRows(rows, root, editing), [rows, root, editing]);
  const selectedIndex = display.findIndex((d) => d.type === "entry" && d.row.entry.path === selected);

  // TanStack Virtual returns fresh functions each render on purpose; nothing here is memoized on them.
  // eslint-disable-next-line react-hooks/incompatible-library
  const virtualizer = useVirtualizer({
    count: display.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_HEIGHT,
    overscan: 12,
  });

  const store = useFileTreeStore.getState;
  const rowId = (index: number) => `${treeId}-row-${index}`;

  const selectIndex = (index: number) => {
    const item = display[Math.max(0, Math.min(display.length - 1, index))];
    if (item?.type !== "entry") return;
    store().select(item.row.entry.path);
    virtualizer.scrollToIndex(display.indexOf(item));
  };

  const activate = (entry: DirectoryEntryView, focus: boolean) => {
    if (entry.kind === "directory") void store().toggleExpanded(entry.path);
    else onOpenFile(entry.path, { focus });
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    // Keys typed in the inline name input are its own.
    if (event.target !== event.currentTarget) return;
    const native = event.nativeEvent;
    const current = entryAt(selected);
    const shortcut = scopedShortcutFor("tree", native);
    if (shortcut) {
      claim(event);
      menu.runShortcut(shortcut, current);
      return;
    }
    if (scopedShortcutFor("panel", native) === "terminal.focus") {
      claim(event);
      onEscape?.();
      return;
    }
    const row = rows.find((r) => r.entry.path === selected);
    switch (event.key) {
      case "ArrowDown":
        claim(event);
        selectIndex(selectedIndex < 0 ? 0 : selectedIndex + 1);
        break;
      case "ArrowUp":
        claim(event);
        selectIndex(selectedIndex < 0 ? 0 : selectedIndex - 1);
        break;
      case "ArrowRight":
        claim(event);
        if (row?.entry.kind === "directory" && !row.expanded) void store().expand(row.entry.path);
        else selectIndex(selectedIndex + 1);
        break;
      case "ArrowLeft":
        claim(event);
        if (row?.expanded) store().collapse(row.entry.path);
        else if (row && parentOf(row.entry.path) !== root) store().select(parentOf(row.entry.path));
        break;
      case "Enter":
        if (current) {
          claim(event);
          activate(current, true);
        }
        break;
    }
  };

  const rowPathAt = (target: EventTarget) =>
    (target as HTMLElement).closest<HTMLElement>("[data-path]")?.dataset.path ?? null;

  const onContextMenu = (event: MouseEvent<HTMLDivElement>) => {
    menu.openMenuAt(rowPathAt(event.target));
  };

  /** The folder a drop at `target` lands in: a folder row itself, a file row's folder, or the root. */
  const dropFolderAt = (target: EventTarget): string | null => {
    const from = dragged.current;
    if (!from) return null;
    const folder = folderOf(root, entryAt(rowPathAt(target)));
    return isInside(from, folder) || parentOf(from) === folder ? null : folder;
  };

  const startDrag = (path: string, event: DragEvent<HTMLDivElement>) => {
    dragged.current = path;
    event.dataTransfer.effectAllowed = "move";
    event.dataTransfer.setData("text/plain", path);
  };

  const onDragOver = (event: DragEvent<HTMLDivElement>) => {
    const folder = dropFolderAt(event.target);
    if (!folder) return;
    event.preventDefault();
    event.dataTransfer.dropEffect = "move";
    setDropFolder(folder);
  };

  const onDrop = async (event: DragEvent<HTMLDivElement>) => {
    const from = dragged.current;
    const folder = dropFolderAt(event.target);
    dragged.current = null;
    setDropFolder(null);
    if (!from || !folder) return;
    event.preventDefault();
    const moved = await store().move(from, folder);
    if (moved) onPathMoved?.(from, moved.path);
  };

  /** A row's git color and what it means (its tooltip). */
  const gitOf = (entry: DirectoryEntryView): RowGit | null => {
    const file = decorations.files.get(entry.path);
    if (file) {
      const status = t(`changes.fileStatus.${file.status}`);
      return { decoration: file.decoration, label: file.staged ? t("changes.fileStatus.staged", { status }) : status };
    }
    const folder = entry.kind === "directory" ? decorations.folders.get(entry.path) : undefined;
    return folder ? { decoration: folder, label: t("changes.fileStatus.folder") } : null;
  };

  const emptyText = onlyChanges
    ? NO_CHANGES_TEXT[decorations.state]
    : rootLoaded
      ? "files.tree.emptyFolder"
      : "files.tree.loading";
  const saysEmpty = display.length === 0 || (!onlyChanges && !rootLoaded);

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <FileTreeToolbar root={root} onCreate={(mode) => void menu.startCreate(mode, entryAt(selected))} />
      {onlyChanges && decorations.truncated && (
        <p className="px-2 pb-1 text-xs text-muted-foreground">{t("files.tree.changesTruncated")}</p>
      )}

      <ContextMenu.Root>
        <ContextMenu.Trigger asChild>
          <div
            ref={scrollRef}
            role="tree"
            tabIndex={0}
            aria-label={t("files.tree.label")}
            aria-activedescendant={selectedIndex >= 0 ? rowId(selectedIndex) : undefined}
            onKeyDown={onKeyDown}
            onContextMenu={onContextMenu}
            onDragOver={onDragOver}
            onDragLeave={() => {
              setDropFolder(null);
            }}
            onDrop={(event) => void onDrop(event)}
            className={cn(
              "relative min-h-0 flex-1 overflow-auto rounded-sm text-sm outline-none focus-visible:ring-1 focus-visible:ring-ring",
              dropFolder === root && "bg-accent/40",
            )}
          >
            {saysEmpty && <p className="px-2 py-1 text-xs text-muted-foreground">{t(emptyText)}</p>}
            <div role="none" className="relative w-full" style={{ height: virtualizer.getTotalSize() }}>
              {virtualizer.getVirtualItems().map((item) => {
                const row = display[item.index];
                if (!row) return null;
                if (row.type === "input") {
                  return (
                    <NewEntryRow
                      key={`input-${row.parent}`}
                      mode={row.mode}
                      depth={row.depth}
                      start={item.start}
                      onCommit={(name) => void menu.commitCreate(row.mode, row.parent, name)}
                      onCancel={menu.endEditing}
                    />
                  );
                }
                const { entry } = row.row;
                return (
                  <FileTreeRow
                    key={entry.path}
                    id={rowId(item.index)}
                    row={row.row}
                    start={item.start}
                    selected={entry.path === selected}
                    renaming={editing?.mode === "rename" && editing.path === entry.path}
                    dropTarget={dropFolder === entry.path}
                    git={gitOf(entry)}
                    onClick={() => {
                      store().select(entry.path);
                      activate(entry, false);
                    }}
                    onDoubleClick={() => {
                      if (entry.kind !== "directory") onOpenFile(entry.path, { focus: true });
                    }}
                    onDragStart={(event) => {
                      startDrag(entry.path, event);
                    }}
                    onDragEnd={() => {
                      dragged.current = null;
                      setDropFolder(null);
                    }}
                    onRename={(name) => void menu.commitRename(entry.path, name)}
                    onCancelRename={menu.endEditing}
                  />
                );
              })}
            </div>
          </div>
        </ContextMenu.Trigger>
        <FileTreeMenu menu={menu} />
      </ContextMenu.Root>

      <ConfirmDeleteDialog entry={menu.confirming} onConfirm={menu.confirmDelete} onCancel={menu.cancelDelete} />
    </div>
  );
}
