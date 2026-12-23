import { CsvTable } from "../CsvTable";
import { Code, Eye } from "lucide-react";
import { useCallback, useEffect, useRef, type KeyboardEvent } from "react";
import { useTranslation } from "react-i18next";
import { isDirty, isTable } from "../../../domain/openFile";
import { openFile, useEditorStore } from "@/features/files/ui/stores/editorStore";
import { cn } from "@/shared/lib/utils";
import { scopedShortcutFor, useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { CodeEditor, type FileViewProps } from "../editor/CodeEditor";
import { FileNotice } from "../editor/FileNotice";
import { useOpenFile } from "../../hooks/useOpenFile";
import { MarkdownContent } from "./MarkdownContent";

/**
 * A Markdown file: rendered by default, its source (the code editor) on `Ctrl+Shift+V` or the
 * toolbar toggle. The rendered view follows the buffer, so unsaved edits show too.
 */
export function MarkdownViewer({ root, path, extraExtensions, onEscape, className }: FileViewProps) {
  const { t } = useTranslation();
  const file = useOpenFile(root, path);
  const wantsFocus = useEditorStore((s) => s.pendingFocus === path);
  const renderedRef = useRef<HTMLDivElement>(null);
  const showingSource = file?.markdownSource ?? false;
  const toggleLabel = showingSource ? t("files.markdown.showRendered") : t("files.markdown.showSource");
  const toggleTitle = useShortcutTitle(toggleLabel, "markdown.toggleSource");

  const onOpenFile = useCallback(
    (target: string) => {
      void openFile(root, target, { focus: true });
    },
    [root],
  );

  useEffect(() => {
    if (!wantsFocus || showingSource || !renderedRef.current) return;
    renderedRef.current.focus();
    useEditorStore.getState().focusTaken(path);
  }, [wantsFocus, showingSource, path, file?.content.kind]);

  if (!file) return null;
  if (file.content.kind !== "text") return <FileNotice file={file} />;

  const toggle = () => {
    useEditorStore.getState().toggleMarkdownSource(path);
    useEditorStore.getState().activate(path);
  };
  const ToggleIcon = showingSource ? Eye : Code;

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const native = event.nativeEvent;
    const shortcut = scopedShortcutFor("editor", native);
    const claim = () => {
      event.preventDefault();
      event.stopPropagation();
    };
    if (shortcut === "markdown.toggleSource") {
      claim();
      toggle();
    } else if (shortcut === "editor.save") {
      claim();
      void useEditorStore.getState().save(path);
    } else if (scopedShortcutFor("panel", native) === "terminal.focus" && !isDirty(file)) {
      claim();
      onEscape?.();
    }
  };

  return (
    <div className={cn("flex min-h-0 flex-1 flex-col", className)}>
      <div className="flex items-center justify-end border-b border-border px-2 py-0.5">
        <Button
          variant="ghost"
          size="xs"
          aria-pressed={showingSource}
          title={toggleTitle}
          onClick={toggle}
        >
          <ToggleIcon aria-hidden />
          {toggleLabel}
        </Button>
      </div>
      {showingSource ? (
        <CodeEditor
          root={root}
          path={path}
          {...(extraExtensions ? { extraExtensions } : {})}
          {...(onEscape ? { onEscape } : {})}
        />
      ) : (
        <div
          ref={renderedRef}
          role="document"
          tabIndex={0}
          aria-label={file.name}
          onKeyDown={onKeyDown}
          className="min-h-0 flex-1 overflow-auto px-6 py-4 outline-none"
        >
          {isTable(path) ? <CsvTable source={file.content.buffer} /> : <MarkdownContent
            source={file.content.buffer}
            documentPath={path}
            root={root}
            onOpenFile={onOpenFile}
          />}
        </div>
      )}
    </div>
  );
}
