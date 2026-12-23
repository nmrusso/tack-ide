import { describe, expect, it } from "vitest";
import { pictureOf, pngOf } from "@/shared/testing/pictures";
import { pictureSize, pictureState } from "./imageSize";

const text = (value: string) => Array.from(value, (char) => char.charCodeAt(0));
const big = (value: number) => [value >> 8, value & 255];
const little = (value: number) => [value & 255, value >> 8];

const segment = (type: number, content: number[]) => [0xff, type, ...big(content.length + 2), ...content];
const frame = (width: number, height: number, type = 0xc0) => segment(type, [8, ...big(height), ...big(width), 3]);
const jpeg = (...parts: number[][]) => pictureOf("jpeg", [0xff, 0xd8, ...parts.flat()]);

const gif = (screen: [number, number], ...parts: number[][]) =>
  pictureOf("gif", [...text("GIF89a"), ...little(screen[0]), ...little(screen[1]), 0x80, 0, 0, 0, 0, 0, 255, 255, 255, ...parts.flat()]);
const gifFrame = (left: number, top: number, width: number, height: number) => [0x2c, ...[left, top, width, height].flatMap(little), 0];

const webp = (chunk: string, content: number[]) => pictureOf("webp", [...text("RIFF"), 0, 0, 0, 0, ...text("WEBP"), ...text(chunk), 0, 0, 0, 0, ...content]);

describe("the size of a picture, from its first bytes", () => {
  it.each([
    ["a PNG", pngOf(6016, 3384), 6016, 3384],
    ["a JPEG", jpeg(segment(0xe0, text("JFIF")), frame(640, 480)), 640, 480],
    // A camera's data (with a small copy's own frame in it), a table, filling, then a progressive frame.
    ["a JPEG from a camera", jpeg(segment(0xe1, [...frame(160, 120), ...Array<number>(40_000).fill(7)]), segment(0xc4, [1, 2]), [0xff], frame(4000, 3000, 0xc2)), 4000, 3000],
    ["a GIF", gif([320, 200], [0x21, 0xf9, 4, 0, 0, 0, 0, 0], gifFrame(0, 0, 320, 200)), 320, 200],
    ["a GIF whose first frame is larger than it says", gif([1, 1], [0x21, 0xff, 2, 1, 1, 3, 1, 1, 1, 0], gifFrame(10, 0, 30_000, 30_000)), 30_010, 30_000],
    ["a WebP", webp("VP8 ", [0, 0, 0, 0x9d, 0x01, 0x2a, ...little(1440), ...little(900)]), 1440, 900],
    ["a lossless WebP", webp("VP8L", [0x2f, 0x9f, 0xc5, 0xe0, 0x00]), 1440, 900],
    ["an extended WebP", webp("VP8X", [0, 0, 0, 0, 0x9f, 0x05, 0, 0x83, 0x03, 0]), 1440, 900],
  ])("is read of %s", (_what, source, width, height) => {
    expect(pictureSize(source)).toEqual({ width, height });
  });

  it.each([
    ["another type", "data:image/svg+xml,<svg/>"],
    ["another type in base64", pictureOf("bmp", text("BM123456789012345678901234567890"))],
    ["one cut short", pngOf().slice(0, 40)],
    ["no size", pngOf(0, 600)],
    ["a JPEG with no frame", jpeg(segment(0xe0, text("JFIF")), [0xff, 0xda, 0, 2])],
    ["a JPEG that ends", jpeg(segment(0xe0, text("JFIF")))],
    ["a JPEG with a broken segment", jpeg([0xff, 0xe0, 0, 0], frame(1, 1))],
    ["a GIF with no frame", gif([10, 10], [0x3b])],
    ["a GIF that ends in an extension", gif([10, 10], [0x21, 0xf9, 4, 0])],
    ["no base64", "data:image/png;base64,%%%%"],
    ["nothing", "data:image/png;base64,"],
  ])("is unknown for %s", (_what, source) => {
    expect(pictureSize(source)).toBeNull();
    expect(pictureState(source)).toBe("unknown");
  });
});

it("draws a 6K screen and a long page, never one that takes gigabytes", () => {
  expect(pictureState(pngOf(6016, 3384))).toBe("drawable");
  expect(pictureState(pngOf(1440, 30_000))).toBe("drawable");
  expect(pictureState(pngOf(30_000, 30_000))).toBe("tooLarge");
  expect(pictureState(pngOf(4_294_967_295, 4_294_967_295))).toBe("tooLarge");
});
