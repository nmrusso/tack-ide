import {
  closeReferencePanel,
  findReferences,
  hoverTooltips,
  jumpToDefinition,
  serverCompletion,
  serverDiagnostics,
  type LSPClientExtension,
} from "@codemirror/lsp-client";
import { EditorState, type Extension } from "@codemirror/state";
import { keymap, type Command, type KeyBinding } from "@codemirror/view";
import { i18n } from "@/shared/i18n";
import { effectiveBindings, type KeyCombo, type ShortcutId } from "@/shared/shortcuts";

const CODEMIRROR_KEYS: Readonly<Record<string, string>> = {
  Esc: "Escape",
  Del: "Delete",
  Space: "Space",
};

/** A registry combo in CodeMirror's notation (`Shift+F12` → `Shift-F12`, `Ctrl+S` → `Ctrl-s`). */
function codeMirrorKey(combo: KeyCombo): string {
  const key = CODEMIRROR_KEYS[combo.key] ?? (combo.key.length === 1 ? combo.key.toLowerCase() : combo.key);
  const modifiers = [
    combo.ctrl ? "Ctrl-" : "",
    combo.alt ? "Alt-" : "",
    combo.shift ? "Shift-" : "",
    combo.meta ? "Meta-" : "",
  ].join("");
  return modifiers + key;
}

/**
 * Key bindings of a registry shortcut (its effective bindings when the editor is created), so the
 * editor, menus and the `F1` sheet agree.
 */
function bind(id: ShortcutId, run: Command, preventDefault = true): KeyBinding[] {
  return effectiveBindings(id).map((combo) => ({ key: codeMirrorKey(combo), run, preventDefault }));
}

/**
 * The language features every client gives its editors: completion, hover, diagnostics, and the
 * definition / references keys. Rename, format and signature help are left out on purpose (their
 * default keys collide with app shortcuts: `F2` renames the session).
 */
export function languageFeatures(): (Extension | LSPClientExtension)[] {
  return [
    serverCompletion(),
    hoverTooltips(),
    serverDiagnostics(),
    keymap.of([
      ...bind("editor.goToDefinition", jumpToDefinition),
      ...bind("editor.findReferences", findReferences),
      // Falls through (to "back to the terminal") when no references list is open.
      ...bind("editor.closeReferences", closeReferencePanel, false),
    ]),
  ];
}

/** `@codemirror/lsp-client`'s own texts in the app's language (read when the editor is created). */
export function languagePhrases(): Extension {
  return EditorState.phrases.of({
    "Find definition failed": i18n.t("language.editor.definitionFailed"),
    "Finding references failed": i18n.t("language.editor.referencesFailed"),
    "Reference list": i18n.t("language.editor.referenceList"),
    close: i18n.t("language.editor.close"),
  });
}
