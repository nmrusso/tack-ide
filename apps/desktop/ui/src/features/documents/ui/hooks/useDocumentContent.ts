import { useEffect, useState } from "react";
import type { FileContentView } from "@/bindings";
import { toUiError } from "@/shared/adapters/commandError";
import * as api from "../../adapters/documentsApi";
import type { DocumentFailure, SessionDocument } from "../../domain/types";
import { useDocumentsStore } from "../stores/documentsStore";

/** What was read of a document, or why it could not be. */
export type DocumentContent = FileContentView | { readonly kind: "failed"; readonly failure: DocumentFailure };

interface ReadDocument {
  readonly sessionId: string;
  /** The document it is the content of: the one before while the next is read, so going through images does not blink. */
  readonly path: string;
  readonly content: DocumentContent;
}

/** The content of a session's document, read again when the document changes; `null` until something was read. */
export function useDocumentContent(sessionId: string, { path, lastAt }: SessionDocument): ReadDocument | null {
  const [read, setRead] = useState<ReadDocument | null>(null);

  useEffect(() => {
    let isCurrent = true;
    const keep = (content: DocumentContent) => {
      if (isCurrent) setRead({ sessionId, path, content });
    };
    api.readDocument(sessionId, path).then(keep, (error: unknown) => {
      const failure = toUiError(api.isDocumentCommandError, error, "documents: reading one").kind;
      keep({ kind: "failed", failure });
      // Its row says so too.
      if (failure === "notFound") void useDocumentsStore.getState().load(sessionId);
    });
    return () => {
      isCurrent = false;
    };
    // `lastAt`: written again, it is read again.
  }, [sessionId, path, lastAt]);

  return read?.sessionId === sessionId ? read : null;
}
