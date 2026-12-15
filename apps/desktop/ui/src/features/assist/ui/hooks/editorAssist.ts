import { isolateHistory } from "@codemirror/commands";
import type { Extension } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { assistTargetOf } from "@/features/assist/domain/assistTarget";
import { useAssistStore, type AssistSession } from "@/features/assist/ui/stores/assistStore";
import { languageIdForPath } from "@/features/language";
import { matchesShortcut } from "@/shared/shortcuts";
import {
  AssistHost,
  assistAnchor,
  assistExtension,
  hideAssist,
  markAssistRemoved,
  showAssist,
} from "../../adapters/assistExtension";

/**
 * Text for "insert at the cursor": a block keeps its own line — at the start of a line it ends with
 * a line break, at the end of a non-empty one it starts with one.
 */
function blockAt(view: EditorView, at: number, code: string): string {
  const line = view.state.doc.lineAt(at);
  if (at === line.from) return code.endsWith("\n") ? code : `${code}\n`;
  if (at === line.to) return `\n${code}`;
  return code;
}

/**
 * The code assistant of one file's editor: its CodeMirror `extension` (widget, marked lines, keys)
 * and what the keys and the panel do with the store's request of that file. Results go through the
 * editor's buffer as one undoable change, never to disk.
 */
export class EditorAssist {
  readonly host = new AssistHost();
  readonly extension: Extension;
  /** The editor the open request belongs to. */
  private openedIn: EditorView | null = null;

  constructor(
    readonly root: string,
    readonly path: string,
  ) {
    this.extension = assistExtension(this.host, (event, view) => this.onKey(event, view));
  }

  private session(): AssistSession | null {
    return useAssistStore.getState().sessions[this.path] ?? null;
  }

  /** `Ctrl+K` opens (or returns to) the request; while one is open, `Ctrl+Enter` accepts and `Esc` dismisses. */
  onKey(event: KeyboardEvent, view: EditorView): boolean {
    if (matchesShortcut("assist.open", event)) {
      this.open(view);
      return true;
    }
    const session = this.session();
    if (!session) return false;
    if (matchesShortcut("assist.accept", event) && session.phase === "done" && session.result?.kind === "edit") {
      this.accept(view);
      return true;
    }
    if (matchesShortcut("assist.dismiss", event)) {
      this.dismiss(view);
      return true;
    }
    return false;
  }

  /** Opens the prompt under the selection (or the cursor); with one open, gives it the keyboard. */
  open(view: EditorView): void {
    if (this.session()) {
      this.host.current()?.querySelector<HTMLElement>("textarea, [role='group']")?.focus();
      return;
    }
    const { range, ...snapshot } = assistTargetOf(view.state);
    const opened = useAssistStore
      .getState()
      .open({ root: this.root, path: this.path, language: languageIdForPath(this.path), ...snapshot });
    this.openedIn = view;
    view.dispatch({ effects: showAssist.of({ key: opened.key, ...range }) });
  }

  /** Puts an Edit result in place of its target. */
  accept(view: EditorView): void {
    const result = this.session()?.result;
    const anchor = assistAnchor(view.state, this.host);
    if (result?.kind !== "edit" || !anchor) return;
    this.apply(view, anchor.from, anchor.to, result.replacement);
  }

  /** `Esc`: a running request is cancelled (back to its prompt); anything else closes. */
  dismiss(view: EditorView): void {
    if (this.session()?.phase === "running") useAssistStore.getState().cancel(this.path);
    else this.close(view);
  }

  /** Inserts code at the editor's cursor, on its own line. */
  insert(view: EditorView, code: string): void {
    const at = view.state.selection.main.head;
    this.apply(view, at, at, blockAt(view, at, code));
  }

  /** Replaces the target with code. */
  replace(view: EditorView, code: string): void {
    const anchor = assistAnchor(view.state, this.host);
    if (anchor) this.apply(view, anchor.from, anchor.to, code);
  }

  /** Closes the request and gives the keyboard back to the editor. */
  close(view: EditorView): void {
    useAssistStore.getState().close(this.path);
    if (assistAnchor(view.state, this.host)) view.dispatch({ effects: hideAssist.of(null) });
    view.focus();
  }

  /**
   * Brings the editor in line with the request now: the target's lines show as removed under an Edit
   * result, the widget goes once the request closes, and a new editor (the file reloaded) ends the
   * request opened in the old one.
   */
  sync(view: EditorView): void {
    const session = this.session();
    const anchor = assistAnchor(view.state, this.host);
    if (session && this.openedIn !== null && this.openedIn !== view) {
      this.openedIn = null;
      useAssistStore.getState().close(this.path);
      return;
    }
    if (!session) {
      if (anchor) view.dispatch({ effects: hideAssist.of(null) });
      return;
    }
    const removed = session.phase === "done" && session.result?.kind === "edit" && session.target.kind === "selection";
    if (anchor && anchor.removed !== removed) view.dispatch({ effects: markAssistRemoved.of(removed) });
  }

  private apply(view: EditorView, from: number, to: number, insert: string): void {
    view.dispatch({
      changes: { from, to, insert },
      selection: { anchor: from + insert.length },
      effects: hideAssist.of(null),
      annotations: isolateHistory.of("full"),
      userEvent: "input.assist",
      scrollIntoView: true,
    });
    this.close(view);
  }
}
