import { RevealFile } from "./RevealFile";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { whenEditorView } from "@/features/files/ui/stores/editorViews";
import { MissingLanguageServerNotice, UntrustedFolderNotice, useLanguageExtensions } from "@/features/language";
import { FileView } from "./FileView";

interface FilePaneProps {
  /** The folder the file was opened under (the session's): its language server analyses it. */
  root: string;
  path: string;
  /** `Esc` with nothing pending: back to the terminal. */
  onEscape?: () => void;
}

/**
 * The content of a pane showing an open file: the code editor (or the rendered Markdown) with
 * language intelligence from the file's server, and a notice when that server is not installed or the
 * folder is not trusted.
 * Shows nothing for a file that is not open (a pane left from a saved layout).
 */
export function FilePane(props: FilePaneProps) {
  const open = useEditorStore((s) => s.files.some((f) => f.path === props.path));
  return open ? <OpenFilePane {...props} /> : null;
}

function OpenFilePane({ root, path, onEscape }: FilePaneProps) {
  const extensions = useLanguageExtensions(root, path);
  return (
    <div data-file-pane={path} className="flex h-full min-h-0 w-full flex-col bg-background">
      <div className="flex items-center gap-1 border-b px-2 text-xs text-muted-foreground">
        <RevealFile root={root} path={path} />
        <span className="truncate select-text" title={path}>{path}</span>
      </div>
      <MissingLanguageServerNotice root={root} path={path} className="m-2" />
      <UntrustedFolderNotice
        root={root}
        path={path}
        className="m-2"
        onAnswered={() => {
          void whenEditorView(path).then((view) => view?.focus());
        }}
      />
      <FileView root={root} path={path} extraExtensions={extensions} {...(onEscape ? { onEscape } : {})} />
    </div>
  );
}
