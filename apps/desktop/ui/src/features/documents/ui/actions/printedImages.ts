import { pictureSize, type PixelSize } from "@/shared/lib/imageSize";
import * as api from "../../adapters/documentsApi";
import { shrinkImage } from "../../adapters/thumbnail";
import { PREVIEW_BOX } from "../../domain/printedImage";

/** The small copy of an image, twice the size it shows at, for dense screens. */
const COPY_BOX: PixelSize = { width: PREVIEW_BOX.width * 2, height: PREVIEW_BOX.height * 2 };

export interface PrintedImage {
  /** Its small copy, a data URL. */
  readonly source: string;
  readonly size: PixelSize;
}

/** How long a read is waited for: one on a disk that is gone never ends, and must not stop the next ones. */
const READ_LIMIT_MS = 10_000;

/** The end of the last read asked for: the next one waits for it, since each has a whole picture in memory. */
let last: Promise<unknown> = Promise.resolve();

async function read(sessionId: string, path: string, signal: AbortSignal): Promise<PrintedImage | null> {
  try {
    const whole = await api.previewPrintedImage(sessionId, path);
    if (whole === null || signal.aborted) return null;
    const source = await shrinkImage(whole, COPY_BOX);
    const size = source === null ? null : pictureSize(source);
    return source === null || size === null ? null : { source, size };
  } catch (error) {
    // The user asked for nothing: a click on the path is what says what is wrong with it.
    console.warn("no preview for a printed path", error);
    return null;
  }
}

/**
 * The image at a path printed in the session's terminal; `null` when there is none to show. One is read
 * at a time: one given up (`signal`) while it waits is never read.
 */
export function readPrintedImage(sessionId: string, path: string, signal: AbortSignal): Promise<PrintedImage | null> {
  const image = last.then(() => (signal.aborted ? null : read(sessionId, path, signal)));
  last = last.then(() => Promise.race([image, new Promise((end) => setTimeout(end, READ_LIMIT_MS))]));
  return image;
}
