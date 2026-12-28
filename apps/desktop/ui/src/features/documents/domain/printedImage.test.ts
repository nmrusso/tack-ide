import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { IMAGE_EXTENSIONS, isImagePath, placeBeside } from "./printedImage";

describe("isImagePath", () => {
  it("tells an image by its extension, as a click reads the path", () => {
    for (const printed of ["shots/a.png", "~/A.JPG", "a.jpeg:3", "a.gif:3:1", "file:///tmp/a%20b.webp", "file:///tmp/a.png#x", "a.png#L3", "C:\\shots\\a.png"]) {
      expect(isImagePath(printed), printed).toBe(true);
    }
    for (const printed of ["a.rs", "a.pdf", "a.svg", "a.png.sh", "a.png/b", "/tmp/.png", "png", "file:///tmp/a.rs?b.png"]) {
      expect(isImagePath(printed), printed).toBe(false);
    }
  });

  it("knows the images DocumentKind knows", () => {
    const source = readFileSync(
      path.resolve(import.meta.dirname, "../../../../../../../crates/documents/src/domain/types/document_kind.rs"),
      "utf8",
    );
    // Rust changed? Change `IMAGE_EXTENSIONS` with it.
    const arm = /([^{}]*?)=> Some\(Self::Image\)/.exec(source)?.[1] ?? "";
    const known = Array.from(arm.matchAll(/"([^"]+)"/g), ([, extension]) => extension);
    expect(known.sort()).toEqual([...IMAGE_EXTENSIONS].sort());
  });
});

describe("placeBeside (P1)", () => {
  const window = { width: 1200, height: 800 };

  it("is below the mouse, in proportion, within 480×320 and never larger than the picture", () => {
    expect(placeBeside({ x: 100, y: 100 }, { width: 960, height: 400 }, window)).toEqual({ left: 100, top: 116, width: 480, height: 200 });
    expect(placeBeside({ x: 100, y: 100 }, { width: 400, height: 640 }, window)).toEqual({ left: 100, top: 116, width: 200, height: 320 });
    expect(placeBeside({ x: 100, y: 100 }, { width: 32, height: 16 }, window)).toEqual({ left: 100, top: 116, width: 32, height: 16 });
  });

  it("stays in the window at its edges: above the mouse when it does not fit below, and to the left", () => {
    expect(placeBeside({ x: 1190, y: 700 }, { width: 960, height: 640 }, window)).toEqual({ left: 712, top: 364, width: 480, height: 320 });
    expect(placeBeside({ x: 2, y: 100 }, { width: 960, height: 640 }, window)).toMatchObject({ left: 8 });
  });

  it("shrinks to a small window, on the side with more room", () => {
    const place = placeBeside({ x: 150, y: 180 }, { width: 960, height: 640 }, { width: 300, height: 300 });

    expect(place).toEqual({ left: 58, top: 8, width: 234, height: 156 });
  });
});
