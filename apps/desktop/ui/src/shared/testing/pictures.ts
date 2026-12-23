const base64 = (bytes: readonly number[]) => btoa(String.fromCharCode(...bytes));
const word = (value: number) => [value >>> 24, (value >>> 16) & 255, (value >>> 8) & 255, value & 255];

/** A picture (a data URL) from its bytes. */
export const pictureOf = (type: string, bytes: readonly number[]) => `data:image/${type};base64,${base64(bytes)}`;

/** The start of a PNG that says it has this size (jsdom draws none of it); `name` tells it from others. */
export function pngOf(width = 800, height = 600, name = ""): string {
  const text = (value: string) => Array.from(value, (char) => char.charCodeAt(0));
  return pictureOf("png", [0x89, ...text("PNG\r\n\x1a\n"), 0, 0, 0, 13, ...text("IHDR"), ...word(width), ...word(height), 8, 6, 0, 0, 0, ...text(name)]);
}
