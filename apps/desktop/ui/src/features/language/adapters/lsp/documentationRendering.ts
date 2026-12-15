import { LSPPlugin } from "@codemirror/lsp-client";
import { EditorState } from "@codemirror/state";
import { isMarkdownWithinLimits } from "@/shared/lib/markdownLimits";
import { DOCUMENTATION_LIMITS, MAX_HIGHLIGHTED_DOCUMENTATION } from "../../domain/documentationLimits";

type DocToHTML = LSPPlugin["docToHTML"];

/** The editor lsp-client takes the language of a code block from: one with no language highlights none. */
const NO_LANGUAGE = { view: { value: { state: EditorState.create() } } };

/**
 * lsp-client's `docToHTML`, parsing only Markdown within `DOCUMENTATION_LIMITS`. Any other, or one that
 * cannot be parsed, is escaped and shown as it was written.
 */
function withinLimits(render: DocToHTML): DocToHTML {
  return function (this: LSPPlugin, value, defaultKind = "plaintext") {
    const { kind, value: text } = typeof value === "string" ? { kind: defaultKind, value } : value;
    const asWritten = () => render.call(this, text, "plaintext");
    if (kind === "plaintext" || !isMarkdownWithinLimits(text, DOCUMENTATION_LIMITS)) return asWritten();
    const isHighlighted = text.length <= MAX_HIGHLIGHTED_DOCUMENTATION;
    try {
      return render.call(isHighlighted ? this : (Object.create(this, NO_LANGUAGE) as LSPPlugin), text, "markdown");
    } catch (error) {
      // Never the message, which may quote the text.
      console.warn("cannot render a language server's documentation", error instanceof Error ? error.name : typeof error);
      return asWritten();
    }
  };
}

/**
 * Hovers, completions and signature help all render through this method of the library's plugin, and
 * `sanitizeHTML`, its only hook, gets the text once it is parsed: so the method itself is replaced,
 * once, for every editor.
 */
// eslint-disable-next-line @typescript-eslint/unbound-method -- called with the plugin as `this`
LSPPlugin.prototype.docToHTML = withinLimits(LSPPlugin.prototype.docToHTML);
