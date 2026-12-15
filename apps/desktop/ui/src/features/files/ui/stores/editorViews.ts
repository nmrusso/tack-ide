import type { EditorView } from "@codemirror/view";

/**
 * The CodeMirror view of each open file, while its editor is mounted, so integrations can reach an
 * editor once it shows (go to definition in another file moves its cursor there).
 */

const views = new Map<string, EditorView>();
const waiting = new Map<string, Set<(view: EditorView) => void>>();

/** The editor of `path` started. */
export function registerEditorView(path: string, view: EditorView): void {
  views.set(path, view);
  const listeners = waiting.get(path);
  waiting.delete(path);
  for (const listener of listeners ?? []) listener(view);
}

/** Forgets `view` as `path`'s editor, if it still is. */
export function unregisterEditorView(path: string, view: EditorView): void {
  if (views.get(path) === view) views.delete(path);
}

/** The editor of `path` once it shows; `null` if it does not within `timeoutMs`. */
export function whenEditorView(path: string, timeoutMs = 5000): Promise<EditorView | null> {
  const ready = views.get(path);
  if (ready) return Promise.resolve(ready);
  return new Promise((resolve) => {
    const listeners = waiting.get(path) ?? new Set();
    waiting.set(path, listeners);
    const done = (view: EditorView | null) => {
      clearTimeout(timer);
      listeners.delete(done);
      resolve(view);
    };
    const timer = setTimeout(() => {
      done(null);
    }, timeoutMs);
    listeners.add(done);
  });
}

/** No editors known (tests). */
export function resetEditorViews(): void {
  views.clear();
  waiting.clear();
}
