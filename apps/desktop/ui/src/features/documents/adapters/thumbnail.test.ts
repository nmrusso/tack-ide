import { afterEach, expect, it, vi } from "vitest";
import { pictureOf, pngOf } from "@/shared/testing/pictures";
import { shrinkImage } from "./thumbnail";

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

  expect(await shrinkImage(pngOf(30_000, 30_000))).toBeNull();
  await expect(shrinkImage(pictureOf("png", [1, 2, 3]))).rejects.toThrow("size");
  expect(drawn).not.toHaveBeenCalled();

  await expect(shrinkImage(pngOf(6016, 3384))).rejects.toThrow("jsdom");
  expect(drawn).toHaveBeenCalledExactlyOnceWith(pngOf(6016, 3384));
});
