import { useRef, useState } from "react";
import type { DirectoryEntryView, EntryKindView } from "@/bindings";
import type { ShortcutId } from "@/shared/shortcuts";
import { folderOf, type TreeEditing } from "../../domain/fileTree";
import { useFileTreeStore } from "../stores/fileTreeStore";

type NewEntryMode = "newFile" | "newFolder";

interface TreeMenuOptions {
  root: string;
  /** The loaded entry at `path`, if the tree shows it. */
  entryAt: (path: string | null) => DirectoryEntryView | null;
  /** Gives the keyboard back to the tree. */
  focusTree: () => void;
  /** A file was created: it opens with the focus. */
  onOpenFile: (path: string, options: { focus: boolean }) => void;
  /** An entry was renamed (open editors follow it). */
  onPathMoved?: ((from: string, to: string) => void) | undefined;
}

/**
 * What the file tree does to its entries, from its context menu, its toolbar and its scoped shortcuts:
 * inline create and rename (`editing`), delete (a folder asks first: `confirming`), duplicate, copy
 * path, reveal. `menuTarget` is the entry the context menu opened on (`null`: the root's empty space);
 * a menu action that moves the focus on purpose (an inline input, a dialog) keeps it there when the
 * menu closes.
 */
export function useTreeMenu({ root, entryAt, focusTree, onOpenFile, onPathMoved }: TreeMenuOptions) {
  const [editing, setEditing] = useState<TreeEditing | null>(null);
  const [confirming, setConfirming] = useState<DirectoryEntryView | null>(null);
  const [menuTarget, setMenuTarget] = useState<DirectoryEntryView | null>(null);
  /** A menu action moved the focus on purpose (an inline input, a dialog): the menu must not take it back. */
  const keepFocusAfterMenu = useRef(false);
  const store = useFileTreeStore.getState;

  const startCreate = async (mode: NewEntryMode, target: DirectoryEntryView | null) => {
    const parent = folderOf(root, target);
    if (parent !== root) await store().expand(parent);
    setEditing({ mode, parent });
  };

  const startRename = (entry: DirectoryEntryView | null) => {
    if (entry) setEditing({ mode: "rename", path: entry.path, name: entry.name });
  };

  const startDelete = (entry: DirectoryEntryView | null) => {
    if (!entry) return;
    if (entry.kind === "directory") setConfirming(entry);
    else void store().remove(entry.path);
  };

  const duplicate = (entry: DirectoryEntryView | null) => {
    if (entry) void store().duplicate(entry.path);
  };

  const endEditing = () => {
    setEditing(null);
    focusTree();
  };

  const commitCreate = async (mode: NewEntryMode, parent: string, name: string) => {
    setEditing(null);
    const kind: EntryKindView = mode === "newFile" ? "file" : "directory";
    const created = await store().create(parent, name, kind);
    if (created && kind === "file") onOpenFile(created.path, { focus: true });
    else focusTree();
  };

  const commitRename = async (path: string, name: string) => {
    endEditing();
    const renamed = await store().rename(path, name);
    if (renamed) onPathMoved?.(path, renamed.path);
  };

  const runShortcut = (id: ShortcutId, target: DirectoryEntryView | null) => {
    if (id === "files.newFile") void startCreate("newFile", target);
    else if (id === "files.newFolder") void startCreate("newFolder", target);
    else if (id === "files.rename") startRename(target);
    else if (id === "files.delete") startDelete(target);
    else if (id === "files.duplicate") duplicate(target);
  };

  /** The context menu opens on the row at `path` (selected), or on the empty space (`null`). */
  const openMenuAt = (path: string | null) => {
    const entry = entryAt(path);
    setMenuTarget(entry);
    if (entry) store().select(entry.path);
  };

  /** A menu item's handler: runs `action`; `movesFocus` keeps the focus where it puts it. */
  const menuAction = (action: () => void, movesFocus = false) => () => {
    keepFocusAfterMenu.current = movesFocus;
    action();
  };

  /** The menu closed: it gives the focus back unless its action moved it on purpose. */
  const menuClosed = (event: Event) => {
    if (keepFocusAfterMenu.current) event.preventDefault();
    keepFocusAfterMenu.current = false;
  };

  const copyPath = (entry: DirectoryEntryView, relative: boolean) => {
    void store().copyPath(entry.path, relative);
  };

  const reveal = (entry: DirectoryEntryView | null) => {
    void store().reveal(entry?.path ?? root);
  };

  const confirmDelete = (entry: DirectoryEntryView) => {
    setConfirming(null);
    void store().remove(entry.path);
  };

  const cancelDelete = () => {
    setConfirming(null);
  };

  return {
    editing,
    confirming,
    menuTarget,
    startCreate,
    startRename,
    startDelete,
    duplicate,
    endEditing,
    commitCreate,
    commitRename,
    runShortcut,
    openMenuAt,
    menuAction,
    menuClosed,
    copyPath,
    reveal,
    confirmDelete,
    cancelDelete,
  };
}

export type TreeMenu = ReturnType<typeof useTreeMenu>;
