import type { Extension } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import { isDirty, isMarkdown, type OpenFile, type TextContent } from "../../../domain/openFile";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { registerEditorView, unregisterEditorView } from "@/features/files/ui/stores/editorViews";
import { cn } from "@/shared/lib/utils";
import { scopedShortcutFor } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { FilesErrorAlert } from "../FilesErrorAlert";
import { CodeView } from "@/shared/ui/organisms/code-view";
import { canCompare, ConflictCompare, useEditorContribution } from "./editorSlots";
import { FileNotice } from "./FileNotice";
import { useOpenFile } from "../../hooks/useOpenFile";

export interface FileViewProps {
  /** The tree root the file belongs to (every backend call is checked against it). */
  root: string;
  /** Absolute path of the file. */
  path: string;
  /** Editor extensions to add (the LSP client plugs in here). Keep the array stable between renders. */
  extraExtensions?: readonly Extension[];
  /** `Esc` with nothing pending: back to the terminal. */
  onEscape?: () => void;
  className?: string;
}

function ConflictBanner({ file, content, comparable }: { file: OpenFile; content: TextContent; comparable: boolean }) {
  const { t } = useTranslation();
  const store = useEditorStore.getState;
  if (!content.conflict) return null;
  return (
    <div
      role="alert"
      className="flex flex-wrap items-center gap-2 border-b border-border bg-card px-3 py-2 text-xs text-card-foreground"
    >
      <div className="flex min-w-0 flex-1 flex-col">
        <strong className="font-semibold">{t("files.editor.conflict.title")}</strong>
        <span className="text-muted-foreground">{t("files.editor.conflict.body")}</span>
      </div>
      {comparable && (
        <Button size="xs" variant="outline" aria-pressed={file.showDiff} onClick={() => { store().toggleDiff(file.path); }}>
          {file.showDiff ? t("files.editor.conflict.hideDiff") : t("files.editor.conflict.viewDiff")}
        </Button>
      )}
      <Button size="xs" variant="outline" onClick={() => void store().reload(file.path)}>
        {t("files.editor.conflict.reload")}
      </Button>
      <Button size="xs" variant="destructive" onClick={() => void store().overwrite(file.path)}>
        {t("files.editor.conflict.overwrite")}
      </Button>
    </div>
  );
}

const NO_EXTENSIONS: readonly Extension[] = [];

/**
 * CodeMirror editor of one file, backed by the editor store: `Ctrl+S` saves over the version read,
 * an outside change reloads a clean buffer and raises the conflict banner on a dirty one, binary and
 * too-large files show a notice. What the workbench plugs in (`setEditorSlots`) comes after the
 * extra extensions: the gutter of the lines that differ from `HEAD` (clicking a mark opens the
 * file's diff) and the code assistant (`Ctrl+K`, under the selection or the cursor), and the view
 * that compares a conflict's two versions. Keys: `Ctrl+S` (save), `Ctrl+Shift+V` (Markdown source
 * off), `Esc` (back to the terminal when nothing is unsaved); everything else is CodeMirror's.
 */
export function CodeEditor({ root, path, extraExtensions, onEscape, className }: FileViewProps) {
  const { t } = useTranslation();
  const file = useOpenFile(root, path);
  const wantsFocus = useEditorStore((s) => s.pendingFocus === path);
  const viewRef = useRef<EditorView | null>(null);
  const [viewVersion, setViewVersion] = useState(0);
  const [view, setView] = useState<EditorView | null>(null);
  const store = useEditorStore.getState;
  const version = file?.content.kind === "text" ? file.content.version.hash : null;
  const plugged = useEditorContribution({ root, path, version, view });
  const pluggedExtensions = plugged.extensions;
  const extensions = useMemo(
    () => [...(extraExtensions ?? NO_EXTENSIONS), ...pluggedExtensions],
    [extraExtensions, pluggedExtensions],
  );
  const comparable = canCompare();

  const onView = useCallback(
    (view: EditorView | null) => {
      if (view) registerEditorView(path, view);
      else if (viewRef.current) unregisterEditorView(path, viewRef.current);
      viewRef.current = view;
      setView(view);
      setViewVersion((v) => v + 1);
    },
    [path],
  );
  const onChange = useCallback(
    (doc: string) => {
      useEditorStore.getState().edit(path, doc);
    },
    [path],
  );

  useEffect(() => {
    if (!wantsFocus || !viewRef.current) return;
    viewRef.current.focus();
    useEditorStore.getState().focusTaken(path);
  }, [wantsFocus, viewVersion, path]);

  if (!file) return null;
  const { content } = file;
  if (content.kind !== "text") return <FileNotice file={file} />;

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.defaultPrevented) return;
    const native = event.nativeEvent;
    const shortcut = scopedShortcutFor("editor", native);
    const claim = () => {
      event.preventDefault();
      event.stopPropagation();
    };
    if (shortcut === "editor.save") {
      claim();
      void store().save(path);
    } else if (shortcut === "markdown.toggleSource" && isMarkdown(path)) {
      claim();
      store().toggleMarkdownSource(path);
      store().activate(path);
    } else if (scopedShortcutFor("panel", native) === "terminal.focus" && !isDirty(file)) {
      claim();
      onEscape?.();
    }
  };

  const showingDiff = comparable && file.showDiff && content.conflict !== null;
  return (
    // Keys bubble up from CodeMirror; what it handles itself arrives with `defaultPrevented`.
    <div className={cn("flex min-h-0 flex-1 flex-col", className)} onKeyDown={onKeyDown}>
      <ConflictBanner file={file} content={content} comparable={comparable} />
      {content.deleted && (
        <p role="status" className="border-b border-border bg-card px-3 py-1.5 text-xs text-muted-foreground">
          {t("files.editor.deleted")}
        </p>
      )}
      <FilesErrorAlert
        error={content.saveError}
        className="m-2"
      />
      {showingDiff && content.conflict && (
        <ConflictCompare
          sourceKey={`conflict\n${file.path}`}
          original={content.conflict.disk}
          modified={content.buffer}
          fileName={file.name}
          labels={{ original: t("files.editor.conflict.disk"), modified: t("files.editor.conflict.yours") }}
          className="min-h-0 flex-1"
        />
      )}
      <CodeView
        doc={content.buffer}
        docKey={file.revision}
        fileName={file.name}
        onChange={onChange}
        extensions={extensions}
        onView={onView}
        label={t("files.editor.label")}
        className={cn("min-h-0 flex-1", showingDiff && "hidden")}
      />
      {plugged.panel}
    </div>
  );
}
