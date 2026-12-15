/**
 * Text the user pastes, cleaned so it cannot leave the paste or press keys: escape and other control
 * characters (C1 too) are dropped, line breaks and tabs kept; `\r\n` and `\r` become `\n`. The same
 * rules as `PastedText` in `crates/sessions`, which cleans what the app itself sends.
 */
export function cleanPastedText(text: string): string {
  return text.replace(/\r\n?/g, "\n").replace(/(?![\n\t])\p{Cc}/gu, "");
}
