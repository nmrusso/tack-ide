import { baseName, isInside, isSamePath, pathSeparator, relativeTo } from "@/shared/lib/paths";
import type { SessionDocument } from "./types";

/** Where an image is among the images of its session, in the list's order. */
export interface ImagePosition {
  /** From 1. */
  readonly position: number;
  readonly count: number;
  readonly previous: SessionDocument | null;
  readonly next: SessionDocument | null;
}

/** The place of the image at `path` among the ones that can be shown; `null` when it is not listed. */
export function imagePosition(documents: readonly SessionDocument[], path: string): ImagePosition | null {
  const images = documents.filter((document) => document.kind === "image" && (!document.missing || document.path === path));
  const index = images.findIndex((image) => image.path === path);
  if (index < 0) return null;
  return {
    position: index + 1,
    count: images.length,
    previous: images[index - 1] ?? null,
    next: images[index + 1] ?? null,
  };
}

/** The listed document at `path` (however it is spelled), if there is one. */
export function documentAt(documents: readonly SessionDocument[], path: string): SessionDocument | undefined {
  return documents.find((document) => isSamePath(document.path, path));
}

/**
 * A document's folder, short: relative to the session's `root` (the root itself by its name), else from
 * the home folder (`~/…`), else whole.
 */
export function folderLabel(folder: string, root: string, home: string | null): string {
  if (isSamePath(folder, root)) return baseName(root);
  if (isInside(root, folder)) return relativeTo(root, folder);
  if (home === null || !isInside(home, folder)) return folder;
  return isSamePath(folder, home) ? "~" : `~${pathSeparator()}${relativeTo(home, folder)}`;
}
