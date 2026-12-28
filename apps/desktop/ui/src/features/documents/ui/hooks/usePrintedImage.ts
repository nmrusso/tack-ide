import { useEffect, useState, type RefObject } from "react";
import type { TerminalFileHover } from "@/features/terminals";
import { imageToAskFor, placeBeside, type PreviewPlace } from "../../domain/printedImage";
import type { DocumentSession } from "../../domain/types";
import { readPrintedImage } from "../actions/printedImages";

/** How long the mouse stays still on a path before its image is asked for. */
const REST_MS = 300;
/** A leave followed by a hover of the same path within this time is the terminal drawing its rows again. */
const LEAVE_MS = 50;

/** An image on screen and its place. */
export interface ShownImage {
  readonly source: string;
  readonly place: PreviewPlace;
}

/**
 * Follows the mouse over the paths of the terminal (`terminal-file-hover` and `-leave`, from inside
 * `pane`) of a session that works in `root` and calls `show` with the image it rests on, `null` when it goes. Returns what stops it.
 */
function followPrintedPaths(
  pane: HTMLElement,
  { id, root }: DocumentSession,
  show: (image: ShownImage | null) => void,
): () => void {
  const listeners = new AbortController();
  /** The path under the mouse, as the terminal last said. */
  let path: string | null = null;
  let mouse: { x: number; y: number } | null = null;
  /**
   * The mouse moved in the pane since the last key, button or wheel. Without it a hover says nothing of
   * the user: it comes from a redraw, or from where the mouse was before the terminal was hidden.
   */
  let hasMoved = false;
  let rest: ReturnType<typeof setTimeout> | undefined;
  let leaving: ReturnType<typeof setTimeout> | undefined;
  /** A redraw says leave and hover in one go: outside it, the mouse did leave. */
  const hasLeft = () => leaving !== undefined;
  /** The image asked for since the mouse came to the path, shown or not. */
  let asked: AbortController | null = null;

  function hide() {
    clearTimeout(rest);
    asked?.abort();
    asked = null;
    show(null);
  }
  function dismiss() {
    hasMoved = false;
    hide();
  }
  function leavePath() {
    clearTimeout(leaving);
    leaving = undefined;
    path = null;
    hide();
  }

  async function ask(image: string) {
    if (hasLeft()) {
      leavePath();
      return;
    }
    const request = new AbortController();
    asked = request;
    const picture = await readPrintedImage(id, image, request.signal);
    if (request.signal.aborted) return;
    if (hasLeft()) leavePath();
    else if (picture && mouse) {
      show({ source: picture.source, place: placeBeside(mouse, picture.size, { width: window.innerWidth, height: window.innerHeight }) });
    }
  }

  function waitForRest() {
    clearTimeout(rest);
    const image = path === null ? null : imageToAskFor(root, path);
    if (image !== null) rest = setTimeout(() => void ask(image), REST_MS);
  }

  function onMove(event: MouseEvent) {
    if (!(event.target instanceof Node) || !pane.contains(event.target)) {
      if (path !== null) leavePath();
      hasMoved = false;
      return;
    }
    // The webview says a move with the mouse still when what is under it changes.
    if (mouse?.x === event.clientX && mouse.y === event.clientY) return;
    mouse = { x: event.clientX, y: event.clientY };
    // Selecting text.
    if (event.buttons !== 0) return;
    hasMoved = true;
    if (asked === null) waitForRest();
  }

  function onHover(event: Event) {
    const { uri } = (event as CustomEvent<TerminalFileHover>).detail;
    clearTimeout(leaving);
    leaving = undefined;
    if (uri === path) return;
    hide();
    path = uri;
    if (hasMoved) waitForRest();
  }

  function onLeave() {
    clearTimeout(leaving);
    leaving = setTimeout(leavePath, LEAVE_MS);
  }

  const { signal } = listeners;
  pane.addEventListener("terminal-file-hover", onHover, { signal });
  pane.addEventListener("terminal-file-leave", onLeave, { signal });
  // On their way in, before the terminal stops them, and never prevented: they are the terminal's.
  const first = { capture: true, passive: true, signal };
  window.addEventListener("mousemove", onMove, first);
  for (const way of ["keydown", "wheel", "mousedown"]) window.addEventListener(way, dismiss, first);
  // The window's own, not those of what is in it.
  for (const way of ["blur", "resize"]) window.addEventListener(way, dismiss, { signal });

  return () => {
    listeners.abort();
    leavePath();
  };
}

/** The image at the path the mouse rests on in the terminal inside `pane`, while that is `visible`; else `null`. */
export function usePrintedImage(
  { id, root }: DocumentSession,
  pane: RefObject<HTMLElement | null>,
  visible: boolean,
): ShownImage | null {
  const [shown, setShown] = useState<ShownImage | null>(null);
  useEffect(() => {
    const element = pane.current;
    return element && visible ? followPrintedPaths(element, { id, root }, setShown) : undefined;
  }, [id, root, pane, visible]);
  return shown;
}
