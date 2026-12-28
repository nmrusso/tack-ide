import { useState, type RefObject } from "react";
import { createPortal } from "react-dom";
import { useOverlay } from "@/shared/state/overlays";
import { usePrintedImage } from "../hooks/usePrintedImage";

interface PrintedImagePreviewProps {
  sessionId: string;
  /** The folder the session works in, as `openPrintedPath` takes it. */
  root: string;
  /** What holds the session's terminal. */
  pane: RefObject<HTMLElement | null>;
  /** The terminal is on screen. */
  visible: boolean;
}

/**
 * The image at the path the mouse rests on in a session's terminal (TECHNICAL.md §5, Documents). It is
 * drawn over the window, since a pane clips what it holds, and under the dialogs. It takes neither the
 * mouse nor the focus, and the path is already text for a screen reader.
 */
export function PrintedImagePreview({ sessionId, root, pane, visible }: PrintedImagePreviewProps) {
  const shown = usePrintedImage({ id: sessionId, root }, pane, visible);
  const [element, setElement] = useState<HTMLElement | null>(null);
  // Under a native preview it would not be seen: the ones it crosses hide.
  useOverlay(`printed-image:${sessionId}`, element !== null, element);
  if (!shown) return null;
  return createPortal(
    <img
      ref={setElement}
      src={shown.source}
      alt=""
      aria-hidden
      draggable={false}
      data-printed-image
      className="pointer-events-none fixed z-40 max-w-none bg-popover shadow-lg ring-1 ring-border"
      style={shown.place}
    />,
    document.body,
  );
}
