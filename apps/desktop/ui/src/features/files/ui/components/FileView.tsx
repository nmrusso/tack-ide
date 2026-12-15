import { isMarkdown } from "../../domain/openFile";
import { CodeEditor, type FileViewProps } from "./editor/CodeEditor";
import { MarkdownViewer } from "./markdown/MarkdownViewer";

/** The right view for a file: Markdown rendered (with a source toggle), anything else in the code editor. */
export function FileView(props: FileViewProps) {
  return isMarkdown(props.path) ? <MarkdownViewer {...props} /> : <CodeEditor {...props} />;
}
