/**
 * The characters a text can hold without showing them: they hide text from the reader or reorder
 * what is seen, while an agent or a shell reads them. The same ones the reviews module warns about
 * (`invisible_characters.rs`), plus control characters other than the line break and the tab.
 */
const INVISIBLE: readonly (readonly [number, number])[] = [
  // Control characters.
  [0x00, 0x08],
  [0x0b, 0x1f],
  [0x7f, 0x9f],
  // Soft hyphen.
  [0xad, 0xad],
  // Arabic letter mark (bidirectional).
  [0x61c, 0x61c],
  // Hangul fillers.
  [0x115f, 0x1160],
  [0x180e, 0x180e],
  // Zero-width characters and bidirectional marks.
  [0x200b, 0x200f],
  // Line and paragraph separators, bidirectional embeddings and overrides.
  [0x2028, 0x202e],
  // Word joiner, invisible operators, bidirectional isolates.
  [0x2060, 0x206f],
  [0x3164, 0x3164],
  // Zero-width no-break space (byte order mark).
  [0xfeff, 0xfeff],
  [0xffa0, 0xffa0],
  // Interlinear annotations.
  [0xfff9, 0xfffb],
  // Musical formatting.
  [0x1d173, 0x1d17a],
  // Tags.
  [0xe0000, 0xe007f],
  // Variation selectors supplement.
  [0xe0100, 0xe01ef],
];

const escaped = (code: number) => `\\u{${code.toString(16)}}`;

/** One invisible character, captured: `split` then gives text and character by turns. */
const ONE_INVISIBLE = new RegExp(`([${INVISIBLE.map(([first, last]) => `${escaped(first)}-${escaped(last)}`).join("")}])`, "u");

/** A stretch of a text as it can be shown; a `hidden` one is an invisible character's code (`U+202E`). */
export interface VisiblePart {
  text: string;
  hidden: boolean;
}

const codeOf = (character: string) => `U+${(character.codePointAt(0) ?? 0).toString(16).toUpperCase().padStart(4, "0")}`;

/** `text` with each character that does not show apart, as its code. */
export function visibleParts(text: string): VisiblePart[] {
  return text
    .split(ONE_INVISIBLE)
    .map((part, index) => (index % 2 === 1 ? { text: codeOf(part), hidden: true } : { text: part, hidden: false }))
    .filter((part) => part.text !== "");
}

/** `text` with its invisible characters written as their codes, where only plain text fits (a name, a tooltip). */
export function toVisible(text: string): string {
  return visibleParts(text)
    .map((part) => part.text)
    .join("");
}
