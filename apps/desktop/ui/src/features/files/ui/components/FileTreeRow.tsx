import { ChevronDown, ChevronRight } from "lucide-react";
import type { CSSProperties, DragEvent } from "react";
import { useTranslation } from "react-i18next";
import { cn } from "@/shared/lib/utils";
import { StatusDot } from "@/shared/ui/atoms/status-dot";
import type { TreeRow } from "../../domain/fileTree";
import type { GitDecoration } from "../../domain/treeDecorations";
import { FileIcon } from "./icons/FileIcon";
import { NameInput } from "./NameInput";

export const ROW_HEIGHT = 24;
const INDENT = 12;

/** Git status colors (theme tokens): a file's name, a folder's dot. */
const GIT_TEXT: Record<GitDecoration, string> = {
  added: "text-git-added",
  modified: "text-git-modified",
  conflicted: "text-git-conflicted",
};
const GIT_DOT: Record<GitDecoration, string> = {
  added: "bg-git-added",
  modified: "bg-git-modified",
  conflicted: "bg-git-conflicted",
};

/** A row's git color and what it means (its tooltip). */
export interface RowGit {
  decoration: GitDecoration;
  label: string;
}

/** Where a virtual row sits (its offset in the list). */
const placed = (start: number): CSSProperties => ({ height: ROW_HEIGHT, transform: `translateY(${start}px)` });

interface FileTreeRowProps {
  id: string;
  row: TreeRow;
  start: number;
  selected: boolean;
  /** The entry's name is being edited inline. */
  renaming: boolean;
  /** A drag hovers this folder. */
  dropTarget: boolean;
  git: RowGit | null;
  onClick: () => void;
  onDoubleClick: () => void;
  onDragStart: (event: DragEvent<HTMLDivElement>) => void;
  onDragEnd: () => void;
  onRename: (name: string) => void;
  onCancelRename: () => void;
}

/** One entry of the file tree (a `treeitem`): chevron, icon, name or its rename input, git color. */
export function FileTreeRow({
  id,
  row,
  start,
  selected,
  renaming,
  dropTarget,
  git,
  onClick,
  onDoubleClick,
  onDragStart,
  onDragEnd,
  onRename,
  onCancelRename,
}: FileTreeRowProps) {
  const { t } = useTranslation();
  const { entry, depth } = row;
  const isDir = entry.kind === "directory";
  const Chevron = row.expanded ? ChevronDown : ChevronRight;
  const title = [entry.symlink ? `${entry.name} — ${t("files.tree.symlink")}` : null, git?.label ?? null]
    .filter((part) => part !== null)
    .join(" · ");
  return (
    <div
      id={id}
      role="treeitem"
      aria-level={depth + 1}
      aria-expanded={isDir ? row.expanded : undefined}
      aria-selected={selected}
      data-path={entry.path}
      data-kind={entry.kind}
      data-ignored={entry.ignored ? "true" : undefined}
      data-git-status={git?.decoration}
      draggable={!renaming}
      title={title || undefined}
      onClick={onClick}
      onDoubleClick={onDoubleClick}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
      className={cn(
        "absolute top-0 left-0 flex w-full cursor-default items-center gap-1 pr-2 select-none hover:bg-accent/50",
        selected && "bg-accent text-accent-foreground",
        entry.ignored && "opacity-60",
        dropTarget && "bg-accent/40 ring-1 ring-ring ring-inset",
      )}
      style={{ ...placed(start), paddingLeft: 8 + depth * INDENT }}
    >
      {isDir ? (
        <Chevron aria-hidden className="size-4 shrink-0 text-muted-foreground" />
      ) : (
        <span aria-hidden className="w-4 shrink-0" />
      )}
      <FileIcon name={entry.name} kind={entry.kind} expanded={row.expanded} />
      {renaming ? (
        <NameInput
          label={t("files.tree.renameTo", { name: entry.name })}
          initial={entry.name}
          onCommit={onRename}
          onCancel={onCancelRename}
        />
      ) : (
        <span className={cn("truncate text-xs", entry.symlink && "italic", git && !isDir && GIT_TEXT[git.decoration])}>
          {entry.name}
        </span>
      )}
      {git && isDir && !renaming && <StatusDot className={cn("ml-auto", GIT_DOT[git.decoration])} />}
    </div>
  );
}

interface NewEntryRowProps {
  mode: "newFile" | "newFolder";
  depth: number;
  start: number;
  onCommit: (name: string) => void;
  onCancel: () => void;
}

/** The inline input of a new file or folder, first inside the folder it goes into. */
export function NewEntryRow({ mode, depth, start, onCommit, onCancel }: NewEntryRowProps) {
  const { t } = useTranslation();
  const label = mode === "newFile" ? t("files.tree.newFileName") : t("files.tree.newFolderName");
  return (
    <div
      role="none"
      className="absolute top-0 left-0 flex w-full items-center gap-1 pr-2"
      style={{ ...placed(start), paddingLeft: 8 + depth * INDENT + 16 }}
    >
      <FileIcon name="" kind={mode === "newFile" ? "file" : "directory"} />
      <NameInput label={label} onCommit={onCommit} onCancel={onCancel} />
    </div>
  );
}
