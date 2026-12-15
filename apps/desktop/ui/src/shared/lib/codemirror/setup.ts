import { LanguageDescription, syntaxHighlighting } from "@codemirror/language";
import { languages } from "@codemirror/language-data";
import type { Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { classHighlighter } from "@lezer/highlight";
import { basicSetup } from "codemirror";
import "./tokens.css";

/**
 * Dark theme on the app's own colors (index.css). Syntax colors come from `tokens.css` through the
 * `tok-*` classes of `classHighlighter`, the same ones the Markdown view's code blocks use.
 */
const appTheme = EditorView.theme(
  {
    "&": { height: "100%", backgroundColor: "var(--background)", color: "var(--foreground)", fontSize: "13px" },
    ".cm-scroller": { fontFamily: "ui-monospace, SFMono-Regular, Menlo, monospace", lineHeight: "1.5" },
    ".cm-content": { caretColor: "var(--foreground)" },
    ".cm-cursor, .cm-dropCursor": { borderLeftColor: "var(--foreground)" },
    "&.cm-focused .cm-selectionBackground, .cm-selectionBackground, ::selection": {
      backgroundColor: "color-mix(in oklch, var(--ring) 40%, transparent)",
    },
    ".cm-gutters": {
      backgroundColor: "var(--background)",
      color: "var(--muted-foreground)",
      borderRight: "1px solid var(--border)",
    },
    ".cm-activeLine": { backgroundColor: "color-mix(in oklch, var(--accent) 45%, transparent)" },
    ".cm-activeLineGutter": { backgroundColor: "var(--accent)" },
    ".cm-panels": { backgroundColor: "var(--card)", color: "var(--card-foreground)" },
    ".cm-searchMatch": { backgroundColor: "color-mix(in oklch, var(--ring) 35%, transparent)" },
    ".cm-tooltip": { backgroundColor: "var(--popover)", color: "var(--popover-foreground)", border: "1px solid var(--border)" },
  },
  { dark: true },
);

/** What every editor in the app has: basic editing, the app theme and class-based highlighting. */
export const baseExtensions: Extension = [basicSetup, syntaxHighlighting(classHighlighter), appTheme];

/** The language of a file by its name (`main.ts`, `Dockerfile`), `null` when unknown. */
export function languageForFile(fileName: string): LanguageDescription | null {
  return LanguageDescription.matchFilename(languages, fileName);
}

/** The language of a Markdown fence (`ts`, `rust`, `sh`), `null` when unknown. */
export function languageForFence(name: string): LanguageDescription | null {
  return LanguageDescription.matchLanguageName(languages, name, true);
}
