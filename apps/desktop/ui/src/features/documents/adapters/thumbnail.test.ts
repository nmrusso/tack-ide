import { afterEach, expect, it, vi } from "vitest";
import { pictureOf, pngOf } from "@/shared/testing/pictures";
import { shrinkImage } from "./thumbnail";

const BOX = { width: 128, height: 96 };

afterEach(() => {
  vi.unstubAllGlobals();
});

it("draws no picture that is too large, or that does not say how large it is", async () => {
  const drawn = vi.fn();
  vi.stubGlobal("Image", class {
    set src(source: string) {
      drawn(source);
    }
    decode() {
      return Promise.reject(new Error("jsdom draws nothing"));
    }
  });

  expect(await shrinkImage(pngOf(30_000, 30_000), BOX)).toBeNull();
  await expect(shrinkImage(pictureOf("png", [1, 2, 3]), BOX)).rejects.toThrow("size");
  expect(drawn).not.toHaveBeenCalled();

  await expect(shrinkImage(pngOf(6016, 3384), BOX)).rejects.toThrow("jsdom");
  expect(drawn).toHaveBeenCalledExactlyOnceWith(pngOf(6016, 3384));
});

it.each([
  { box: BOX, copy: [128, 64] },
  { box: { width: 960, height: 640 }, copy: [960, 480] },
  { box: { width: 4000, height: 4000 }, copy: [2000, 1000] },
])("draws a copy that fits in $box, in proportion and never larger than the picture", async ({ box, copy }) => {
  vi.stubGlobal("Image", class {
    src = "";
    naturalWidth = 2000;
    naturalHeight = 1000;
    decode = () => Promise.resolve();
  });
  const drawImage = vi.fn();
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({ drawImage } as unknown as null);
  vi.spyOn(HTMLCanvasElement.prototype, "toDataURL").mockReturnValue("data:small");

  expect(await shrinkImage(pngOf(2000, 1000), box)).toBe("data:small");

  expect(drawImage).toHaveBeenCalledExactlyOnceWith(expect.anything(), 0, 0, ...copy);
});
