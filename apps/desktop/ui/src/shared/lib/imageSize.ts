/**
 * The size of a picture, read from its first bytes: a small file may say it is 30000 × 30000 pixels,
 * and drawing it would take gigabytes. Nothing draws a picture before asking here.
 */

export interface PixelSize {
  readonly width: number;
  readonly height: number;
}

/** The largest picture that is drawn, in pixels: about 200 MB once decoded. A 6K screen is 20 million, a long page 30. */
export const MAX_PICTURE_PIXELS = 50_000_000;

/** Whether a picture can be drawn: it is too large, or nobody can tell how large it is. */
export type PictureState = "drawable" | "tooLarge" | "unknown";

/** Reads bytes anywhere in a base64 text, decoding only the ones asked for (fewer at its end). */
type ReadBytes = (offset: number, count: number) => readonly number[];

function bytesOf(base64: string): ReadBytes {
  return (offset, count) => {
    const first = Math.floor(offset / 3);
    const text = atob(base64.slice(first * 4, Math.ceil((offset + count) / 3) * 4));
    return Array.from(text.slice(offset - first * 3, offset - first * 3 + count), (char) => char.charCodeAt(0));
  };
}

const bigEndian = (bytes: readonly number[]) => bytes.reduce((value, byte) => value * 256 + byte, 0);
const littleEndian = (bytes: readonly number[]) => bigEndian([...bytes].reverse());
const ascii = (bytes: readonly number[]) => String.fromCharCode(...bytes);

function pngSize(read: ReadBytes): PixelSize | null {
  if (ascii(read(12, 4)) !== "IHDR") return null;
  return { width: bigEndian(read(16, 4)), height: bigEndian(read(20, 4)) };
}

/** Its size is in the frame's segment, after others that may be long (a camera's data, a small copy). */
function jpegSize(read: ReadBytes): PixelSize | null {
  for (let at = 2; ; ) {
    const [mark, type] = read(at, 2);
    if (mark !== 0xff || type === undefined) return null;
    if (type === 0xff) at += 1; // filling
    else if (type === 0x01 || (type >= 0xd0 && type <= 0xd7)) at += 2; // no content
    else if (type === 0xd9 || type === 0xda) return null; // the picture itself, with no frame before it
    else if (type >= 0xc0 && type <= 0xcf && type !== 0xc4 && type !== 0xc8 && type !== 0xcc) {
      return { width: bigEndian(read(at + 7, 2)), height: bigEndian(read(at + 5, 2)) };
    } else {
      const length = bigEndian(read(at + 2, 2));
      if (length < 2) return null;
      at += 2 + length;
    }
  }
}

/** A first frame larger than the screen the file says makes the picture larger. */
function gifSize(read: ReadBytes): PixelSize | null {
  const screen = { width: littleEndian(read(6, 2)), height: littleEndian(read(8, 2)) };
  const colors = (flags: number) => (flags & 0x80 ? 3 * 2 ** ((flags & 7) + 1) : 0);
  for (let at = 13 + colors(read(10, 1)[0] ?? 0); ; ) {
    const [type] = read(at, 1);
    if (type === 0x2c) {
      const [left, top, width, height] = [1, 3, 5, 7].map((offset) => littleEndian(read(at + offset, 2))) as [number, number, number, number];
      return { width: Math.max(screen.width, left + width), height: Math.max(screen.height, top + height) };
    }
    if (type !== 0x21) return null;
    // An extension: blocks until an empty one.
    at += 2;
    for (let length = read(at, 1)[0] ?? 0; length > 0; length = read(at, 1)[0] ?? 0) at += 1 + length;
    at += 1;
  }
}

function webpSize(read: ReadBytes): PixelSize | null {
  switch (ascii(read(12, 4))) {
    case "VP8X":
      return { width: littleEndian(read(24, 3)) + 1, height: littleEndian(read(27, 3)) + 1 };
    case "VP8L": {
      const bits = littleEndian(read(21, 4));
      return { width: (bits % 2 ** 14) + 1, height: (Math.floor(bits / 2 ** 14) % 2 ** 14) + 1 };
    }
    case "VP8 ":
      return { width: littleEndian(read(26, 2)) % 2 ** 14, height: littleEndian(read(28, 2)) % 2 ** 14 };
    default:
      return null;
  }
}

/** The size a PNG, JPEG, GIF or WebP (a base64 data URL) says it has; `null` when it does not say. */
export function pictureSize(source: string): PixelSize | null {
  const [head] = /^data:[^,]*;base64,/.exec(source) ?? [];
  if (head === undefined) return null;
  try {
    const read = bytesOf(source.slice(head.length));
    const start = ascii(read(0, 12));
    let size: PixelSize | null = null;
    if (start.startsWith("\x89PNG\r\n\x1a\n")) size = pngSize(read);
    else if (start.startsWith("\xff\xd8\xff")) size = jpegSize(read);
    else if (/^GIF8[79]a/.test(start)) size = gifSize(read);
    else if (/^RIFF.{4}WEBP$/s.test(start)) size = webpSize(read);
    return size && size.width > 0 && size.height > 0 ? size : null;
  } catch {
    return null; // not base64
  }
}

/** Whether a picture (a data URL) can be drawn. */
export function pictureState(source: string): PictureState {
  const size = pictureSize(source);
  if (size === null) return "unknown";
  return size.width * size.height > MAX_PICTURE_PIXELS ? "tooLarge" : "drawable";
}
