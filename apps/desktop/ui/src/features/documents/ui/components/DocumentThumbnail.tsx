import { FileIcon } from "@/features/files";
import type { SessionDocument } from "../../domain/types";
import { useThumbnail } from "../hooks/useThumbnail";

/** The place of a row's picture: the same for a thumbnail and an icon, so names line up. */
const PLACE = "flex h-10 w-14 shrink-0 items-center justify-center overflow-hidden rounded-sm";

/** What a document looks like in its row: an image's thumbnail (its icon until it is read), else its type's icon. */
export function DocumentThumbnail({ sessionId, document }: { sessionId: string; document: SessionDocument }) {
  if (document.kind === "image" && !document.missing) return <ImageThumbnail sessionId={sessionId} document={document} />;
  return (
    <span className={PLACE}>
      <FileIcon name={document.name} kind="file" className="size-5" />
    </span>
  );
}

function ImageThumbnail({ sessionId, document }: { sessionId: string; document: SessionDocument }) {
  const { thumbnail, setElement } = useThumbnail(sessionId, document);
  return (
    <span ref={setElement} className={PLACE}>
      {thumbnail === null ? (
        <FileIcon name={document.name} kind="file" className="size-5" />
      ) : (
        <img src={thumbnail} alt="" draggable={false} data-thumbnail className="max-h-full max-w-full border border-border object-contain" />
      )}
    </span>
  );
}
