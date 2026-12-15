import {
  LSPPlugin,
  Workspace,
  type LSPClient,
  type WorkspaceFile,
} from "@codemirror/lsp-client";
import type { Text } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";

/** What the workspace tells its connection about editors coming and going. */
export interface EditorWorkspaceHooks {
  /** An editor opened `uri` (it was not open in this workspace). */
  opened: (uri: string, languageId: string) => void;
  /** The last editor of `uri` went away. */
  closed: (uri: string) => void;
  /** Shows a file that has no editor here (cross-file definition); `null` when it cannot. */
  display: (uri: string) => Promise<EditorView | null>;
}

class EditorFile implements WorkspaceFile {
  constructor(
    readonly uri: string,
    readonly languageId: string,
    public version: number,
    public doc: Text,
    public view: EditorView,
  ) {}

  getView(): EditorView {
    return this.view;
  }
}

/**
 * The files of one language server: one editor per file, like `@codemirror/lsp-client`'s default
 * workspace, plus hooks so the connection can track open documents for the backend. A second editor
 * on an open file takes it over (instead of throwing); only the editor that holds a file closes it.
 */
export class EditorWorkspace extends Workspace {
  files: EditorFile[] = [];
  private readonly versions = new Map<string, number>();

  constructor(
    client: LSPClient,
    private readonly hooks: EditorWorkspaceHooks,
  ) {
    super(client);
  }

  private nextVersion(uri: string): number {
    const version = (this.versions.get(uri) ?? -1) + 1;
    this.versions.set(uri, version);
    return version;
  }

  syncFiles() {
    const updates = [];
    for (const file of this.files) {
      const plugin = LSPPlugin.get(file.view);
      if (!plugin || plugin.unsyncedChanges.empty) continue;
      updates.push({ file, prevDoc: file.doc, changes: plugin.unsyncedChanges });
      file.doc = file.view.state.doc;
      file.version = this.nextVersion(file.uri);
      plugin.clear();
    }
    return updates;
  }

  openFile(uri: string, languageId: string, view: EditorView): void {
    const open = this.files.find((f) => f.uri === uri);
    if (open) {
      open.view = view;
      return;
    }
    const file = new EditorFile(uri, languageId, this.nextVersion(uri), view.state.doc, view);
    this.files.push(file);
    this.client.didOpen(file);
    this.hooks.opened(uri, languageId);
  }

  closeFile(uri: string, view: EditorView): void {
    const file = this.files.find((f) => f.uri === uri);
    if (file?.view !== view) return;
    this.files = this.files.filter((f) => f !== file);
    this.client.didClose(uri);
    this.hooks.closed(uri);
  }

  override displayFile(uri: string): Promise<EditorView | null> {
    const file = this.files.find((f) => f.uri === uri);
    return file ? Promise.resolve(file.view) : this.hooks.display(uri);
  }
}
