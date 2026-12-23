import { useEffect } from "react";
import { useInView } from "@/shared/hooks/useInView";
import type { SessionDocument } from "../../domain/types";
import { thumbnailKey, useThumbnailsStore, wantThumbnail } from "../stores/thumbnailsStore";

/** The thumbnail of an image's row, read once its place (`setElement`) is in view; `null` until then, and for one without. */
export function useThumbnail(
  sessionId: string,
  document: SessionDocument,
): { thumbnail: string | null; setElement: (element: Element | null) => void } {
  const { inView, setElement } = useInView();
  const { path } = document;
  const key = thumbnailKey(sessionId, document);
  const thumbnail = useThumbnailsStore((s) => (inView ? (s.thumbnails.get(key) ?? null) : null));

  useEffect(() => {
    if (!inView) return;
    return wantThumbnail({ key, sessionId, path });
  }, [inView, key, sessionId, path]);

  return { thumbnail, setElement };
}
