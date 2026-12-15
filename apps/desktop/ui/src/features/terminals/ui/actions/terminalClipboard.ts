import { writeClipboardText } from "@/shared/adapters/clipboard";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";
import { terminalLines, terminalSelection } from "../stores/terminalPool";

/** Puts `text` on the clipboard; a refusal shows as a toast. Resolves to whether it was copied. */
async function copy(text: string): Promise<boolean> {
  try {
    await writeClipboardText(text);
    return true;
  } catch (error) {
    console.warn("cannot copy to the clipboard", error);
    showToast(i18n.t("terminals.copyFailed"), "warning");
    return false;
  }
}

/** Copies what is selected in `key`'s terminal; nothing when nothing is. Resolves to whether it copied. */
export function copyTerminalSelection(key: string): Promise<boolean> {
  const selection = terminalSelection(key);
  return selection === "" ? Promise.resolve(false) : copy(selection);
}

/** Copies every line of `key`'s terminal (its whole scrollback, as text). */
export function copyTerminalText(key: string): Promise<boolean> {
  return copy(terminalLines(key, "all").join("\n"));
}
