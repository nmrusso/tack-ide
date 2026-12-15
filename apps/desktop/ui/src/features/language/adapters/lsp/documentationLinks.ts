import type { Extension } from "@codemirror/state";
import { ViewPlugin, type EditorView } from "@codemirror/view";
import { openExternal } from "@/shared/adapters/opener";

const SECONDARY_BUTTON = 2;

/** The link of the server's documentation (hover, completion) under the pointer. */
function documentationLink(event: MouseEvent): HTMLAnchorElement | null {
  if (event.button === SECONDARY_BUTTON || !(event.target instanceof Element)) return null;
  return event.target.closest<HTMLAnchorElement>(".cm-lsp-documentation a[href]");
}

/** Keeps the focus in the editor: losing it closes the completion list before the click arrives. */
function onPress(event: MouseEvent): void {
  if (documentationLink(event)) event.preventDefault();
}

function onClick(event: MouseEvent): void {
  const link = documentationLink(event);
  if (!link) return;
  event.preventDefault();
  void openExternal(link.href);
}

/**
 * Opens the links of the server's documentation in the browser; the app's window never follows them.
 * A middle click arrives as `auxclick`, or as `click` in older WebKit. The listeners sit on the whole
 * editor because tooltips live outside its content, where CodeMirror's own event handlers do not reach.
 */
export const documentationLinks: Extension = ViewPlugin.define((view: EditorView) => {
  view.dom.addEventListener("mousedown", onPress);
  view.dom.addEventListener("click", onClick);
  view.dom.addEventListener("auxclick", onClick);
  return {
    destroy: () => {
      view.dom.removeEventListener("mousedown", onPress);
      view.dom.removeEventListener("click", onClick);
      view.dom.removeEventListener("auxclick", onClick);
    },
  };
});
