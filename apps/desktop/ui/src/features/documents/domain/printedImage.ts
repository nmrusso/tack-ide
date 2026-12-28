import type { PixelSize } from "@/shared/lib/imageSize";
import { localLink } from "@/shared/lib/localLink";

/**
 * The extensions of a picture the app draws (`crates/documents`, `DocumentKind::Image`; a test keeps
 * both lists the same).
 */
export const IMAGE_EXTENSIONS: ReadonlySet<string> = new Set(["png", "jpg", "jpeg", "gif", "webp"]);

const hasImageExtension = (path: string) => IMAGE_EXTENSIONS.has(/[^\\/]\.([a-z]+)$/i.exec(path)?.[1]?.toLowerCase() ?? "");

/** Whether a path, as a terminal printed it (`a.png:3:1`, `file:///tmp/a.png`), is an image's by its extension. */
export function isImagePath(printed: string): boolean {
  const path = /^file:/i.test(printed) ? printed.replace(/[?#].*$/, "") : printed;
  return hasImageExtension(path.replace(/(?::\d+(?:[:-]\d+)?|#L[\dLC-]+)$/, ""));
}

/**
 * What to ask the image of a printed path by; `null` when it is no image's. A file under the session's
 * `root` is asked for whole, since a click opens that one (`openPrintedPath`): the backend would also
 * look for the path as printed in the session's other folders. Any other is the backend's to find, as in
 * a click.
 */
export function imageToAskFor(root: string, printed: string): string | null {
  const local = localLink(root, printed);
  if (local !== null) return hasImageExtension(local) ? local : null;
  return isImagePath(printed) ? printed : null;
}

/** The most a preview takes on screen, in CSS pixels. */
export const PREVIEW_BOX: PixelSize = { width: 480, height: 320 };
/** What stays free between the preview and the mouse, so the path can be read. */
const MOUSE_GAP = 16;
/** What stays free between the preview and the edges of the window. */
const EDGE_GAP = 8;

/** Where a preview goes, in window coordinates. */
export interface PreviewPlace extends PixelSize {
  readonly left: number;
  readonly top: number;
}

/**
 * The place of a picture beside the mouse, whole, in proportion and never larger than it is: below the
 * mouse, or above it when it does not fit. Where it fits on neither side it shrinks to the larger one.
 */
export function placeBeside(mouse: { readonly x: number; readonly y: number }, picture: PixelSize, window: PixelSize): PreviewPlace {
  const below = window.height - mouse.y - MOUSE_GAP - EDGE_GAP;
  const above = mouse.y - MOUSE_GAP - EDGE_GAP;
  const scale = Math.min(
    1,
    Math.min(PREVIEW_BOX.width, window.width - 2 * EDGE_GAP) / picture.width,
    Math.min(PREVIEW_BOX.height, Math.max(below, above)) / picture.height,
  );
  const width = Math.max(1, Math.floor(picture.width * scale));
  const height = Math.max(1, Math.floor(picture.height * scale));
  return {
    width,
    height,
    left: Math.max(EDGE_GAP, Math.min(mouse.x, window.width - EDGE_GAP - width)),
    top: height <= below ? mouse.y + MOUSE_GAP : mouse.y - MOUSE_GAP - height,
  };
}
