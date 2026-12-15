import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { NO_DECORATIONS, type GitDecorations } from "@/features/files/domain/treeDecorations";
import { openFile, useEditorStore } from "@/features/files/ui/stores/editorStore";
import { useFileTreeStore } from "@/features/files/ui/stores/fileTreeStore";
import { cn } from "@/shared/lib/utils";
import { FilesErrorAlert } from "./FilesErrorAlert";
import { FileTree, type FileTreeCallbacks } from "./FileTree";
import { useFilesEvents } from "../hooks/useFilesEvents";

interface FileTreePanelProps extends Partial<FileTreeCallbacks> {
  /** Absolute (canonical) folder the tree shows. */
  root: string;
  /** Whose tree this is (the active session): its expanded folders and selection are remembered. */
  contextKey?: string;
  /** Whose show/hide toggles apply (the project): they are remembered per key, across runs. */
  visibilityKey?: string;
  /** The git status colors of the rows (the workbench passes the worktree's, live). */
  decorations?: GitDecorations;
  className?: string;
}

/**
 * Self-contained file explorer for one root, mountable anywhere (the left sidebar for now): lists
 * it, watches it for outside changes, colors it by the git status it is given (`decorations`) and
 * opens files in the editor area (`openFile`) unless the host passes its own `onOpenFile`.
 */
export function FileTreePanel({
  root,
  contextKey,
  visibilityKey,
  decorations = NO_DECORATIONS,
  className,
  onOpenFile,
  onPathMoved,
  onEscape,
}: FileTreePanelProps) {
  const { t } = useTranslation();
  const error = useFileTreeStore((s) => s.error);
  const dismissError = useFileTreeStore((s) => s.dismissError);

  useEffect(() => {
    void useFileTreeStore.getState().setRoot(root, contextKey, visibilityKey);
  }, [root, contextKey, visibilityKey]);
  useFilesEvents(root);

  return (
    <section aria-label={t("files.tree.label")} className={cn("flex min-h-0 flex-col gap-1", className)}>
      <FileTree
        root={root}
        decorations={decorations}
        onOpenFile={
          onOpenFile ??
          ((path, options) => {
            void openFile(root, path, options);
          })
        }
        onPathMoved={onPathMoved ?? useEditorStore.getState().pathMoved}
        {...(onEscape ? { onEscape } : {})}
      />
      <FilesErrorAlert error={error} onDismiss={dismissError} />
    </section>
  );
}
