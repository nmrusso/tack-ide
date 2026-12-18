import type { PickMode, PreviewAnnotationInput, PreviewPicked } from "./types";

/**
 * The previews' model (TECHNICAL.md §3.5 Preview): what the UI keeps of an open preview, the
 * annotations marked on a run's page, the widths a page can show at, and the pure functions over them.
 */

/** What an annotation marks: an element (Element mode), a region (Capture) or the whole view. */
type AnnotationKind = "element" | "region" | "view";

export interface Annotation {
  id: string;
  kind: AnnotationKind;
  /** The PNG the app saved of the mark (`null` when it could not capture). */
  snapshotPath: string | null;
  /** The snapshot as a `data:` URL, once read. */
  thumbnail: string | null;
  url: string;
  selector: string | null;
  /** CSS pixels. */
  width: number | null;
  height: number | null;
  /** Source file and line, when the page's framework tells. */
  source: string | null;
  /** The start of the element's text. */
  text: string | null;
  note: string;
}

export interface PreviewState {
  id: string;
  runId: string;
  url: string;
  title: string | null;
  canGoBack: boolean;
  canGoForward: boolean;
  picking: PickMode | null;
  /** Whether the app can capture its page (Capture, a mark's image): not on macOS yet. */
  canCapture: boolean;
}

/** The widths a preview can show the page at (CSS pixels); `fill` takes the whole pane. */
export type PreviewWidth = "fill" | "mobile" | "tablet" | "desktop";
export const PREVIEW_WIDTHS: Readonly<Record<PreviewWidth, number | null>> = {
  fill: null,
  mobile: 375,
  tablet: 768,
  desktop: 1280,
};

export const NO_ANNOTATIONS: readonly Annotation[] = [];

/** The open preview of a run, if any. */
export function previewOfRun(previews: Readonly<Record<string, PreviewState>>, runId: string | null): PreviewState | undefined {
  if (runId === null) return undefined;
  return Object.values(previews).find((preview) => preview.runId === runId);
}

/** An annotation for a pick the app captured (`preview-picked`); `null` for a cancel. */
export function annotationOfPick(picked: PreviewPicked, id: string): Annotation | null {
  const { pick, snapshotPath } = picked;
  const base = { id, snapshotPath, thumbnail: null, note: "", source: null, text: null };
  switch (pick.kind) {
    case "cancelled":
      return null;
    case "element":
      return {
        ...base,
        kind: "element",
        url: pick.url,
        selector: pick.element.selector,
        width: pick.element.width,
        height: pick.element.height,
        source: pick.element.source,
        text: pick.element.text || null,
      };
    case "region":
      return {
        ...base,
        kind: "region",
        url: pick.url,
        selector: null,
        width: pick.rect.width === null ? null : Math.round(pick.rect.width),
        height: pick.rect.height === null ? null : Math.round(pick.rect.height),
      };
  }
}

/** What the backend takes to send an annotation. */
export function annotationInput(annotation: Annotation): PreviewAnnotationInput {
  return {
    imagePath: annotation.snapshotPath,
    url: annotation.url,
    selector: annotation.selector,
    width: annotation.width,
    height: annotation.height,
    source: annotation.source,
    note: annotation.note.trim() || null,
  };
}
