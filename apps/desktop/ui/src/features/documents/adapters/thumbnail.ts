import { pictureState } from "@/shared/lib/imageSize";

/** The box a thumbnail fits in, in image pixels: twice the size it shows at, for dense screens. */
const BOX = { width: 128, height: 96 };

/**
 * A small copy of a picture (both data URLs), so a list does not keep the whole ones in memory: a
 * screenshot takes tens of megabytes once drawn. `null` for a picture too large to draw; rejects when
 * it cannot be drawn.
 */
export async function shrinkImage(source: string): Promise<string | null> {
  const state = pictureState(source);
  if (state === "tooLarge") return null;
  if (state === "unknown") throw new Error("a picture that does not say its size");
  const image = new Image();
  image.src = source;
  await image.decode();
  const scale = Math.min(1, BOX.width / image.naturalWidth, BOX.height / image.naturalHeight);
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(1, Math.round(image.naturalWidth * scale));
  canvas.height = Math.max(1, Math.round(image.naturalHeight * scale));
  const context = canvas.getContext("2d");
  if (!context) throw new Error("no canvas to draw the thumbnail on");
  context.imageSmoothingQuality = "high";
  context.drawImage(image, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL("image/png");
}
