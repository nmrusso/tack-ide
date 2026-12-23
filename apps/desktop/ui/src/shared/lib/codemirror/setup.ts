import { LanguageDescription, syntaxHighlighting } from "@codemirror/language";
import { languages } from "@codemirror/language-data";
import type { Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { classHighlighter } from "@lezer/highlight";
import { basicSetup } from "codemirror";
import { followColorScheme } from "./colorScheme";
import "./tokens.css";

/**
 * Theme on the app's own colors (index.css), light and dark. Syntax colors come from `tokens.css` through the
 * `tok-*` classes of `classHighlighter`, the same ones the Markdown view's code blocks use.
 */
const appTheme = EditorView.theme({
  "&": { height: "100%", backgroundColor: "var(--background)", color: "var(--foreground)", fontSize: "13px" },
  ".cm-scroller": { fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace", lineHeight: "1.5" },
  ".cm-content": { caretColor: "var(--foreground)" },
  ".cm-cursor, .cm-dropCursor": { borderLeftColor: "var(--foreground)" },
  // The long selector is CodeMirror's own: a shorter one loses to it while the editor has the focus.
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, ::selection": {
    background: "var(--code-selection)",
  },
  ".cm-gutters": {
    backgroundColor: "var(--background)",
    color: "var(--muted-foreground)",
    borderRight: "1px solid var(--border)",
  },
  ".cm-activeLine": { backgroundColor: "color-mix(in oklch, var(--accent) 45%, transparent)" },
  ".cm-activeLineGutter": { backgroundColor: "var(--accent)" },
  ".cm-panels": { backgroundColor: "var(--card)", color: "var(--card-foreground)" },
  ".cm-searchMatch": { backgroundColor: "var(--code-match)" },
  ".cm-searchMatch-selected": { outline: "1px solid var(--section-amber)" },
  ".cm-tooltip": { backgroundColor: "var(--popover)", color: "var(--popover-foreground)", border: "1px solid var(--border)" },
});

/** What every editor in the app has: basic editing, the app theme and class-based highlighting. */
export const baseExtensions: Extension = [basicSetup, syntaxHighlighting(classHighlighter), appTheme, followColorScheme()];

/** The language of a file by its name (`main.ts`, `Dockerfile`), `null` when unknown. */
export function languageForFile(fileName: string): LanguageDescription | null {
  return LanguageDescription.matchFilename(languages, fileName);
}

/** The language of a Markdown fence (`ts`, `rust`, `sh`), `null` when unknown. */
export function languageForFence(name: string): LanguageDescription | null {
  return LanguageDescription.matchLanguageName(languages, name, true);
}
