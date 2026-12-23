import { create } from "zustand";
import { omitKey } from "@/shared/lib/records";
import { createKeyedLoader, type LoadState } from "@/shared/lib/resource";
import { onSessionClosed } from "@/shared/lib/sessionClosed";
import * as api from "../../adapters/documentsApi";
import { documentAt } from "../../domain/documentList";
import type { DocumentsChange, SessionDocument } from "../../domain/types";

/** What a session's pane shows, and the folder the session worked in when it opened. */
export interface ShownDocument {
  readonly document: SessionDocument;
  readonly root: string;
}

/** A document the system is to open once the user agrees. */
export interface OpenRequest {
  readonly sessionId: string;
  readonly path: string;
}

interface DocumentsState {
  /** Documents by session id, the most recent first, of the sessions something asked for. */
  readonly lists: Readonly<Record<string, readonly SessionDocument[]>>;
  readonly loadStates: Readonly<Record<string, LoadState>>;
  /** The new documents of each session its tab has not shown yet (paths). */
  readonly unseen: Readonly<Record<string, readonly string[]>>;
  /** The session whose documents are in view in the tab, if any. */
  readonly inView: string | null;
  /** What each session's document pane shows. */
  readonly shown: Readonly<Record<string, ShownDocument>>;
  /** The tab was asked to take the keyboard, and has not yet. */
  readonly wantsFocus: boolean;
  /** The session whose document pane was asked to take the keyboard, and has not yet (it may not be drawn). */
  readonly paneWantsFocus: string | null;
  /** A document reached from a link, whose text may name another file: the user is asked before the system opens it. */
  readonly openRequest: OpenRequest | null;
  /** The user's home folder, once known (folders under it show as `~/…`). */
  readonly home: string | null;
  /** Lists a session's documents (again). */
  load: (sessionId: string) => Promise<void>;
  /** Follows one `documents-changed` event: a listed session is listed again, the new ones out of view are counted. */
  apply: (change: DocumentsChange) => void;
  /** The tab shows a session's documents now (they are new no more), or none (`null`). */
  setInView: (sessionId: string | null) => void;
  /** A session's pane shows `shown`, or nothing (`null`). */
  setShown: (sessionId: string, shown: ShownDocument | null) => void;
  /** A session closed: everything kept for it goes. */
  forget: (sessionId: string) => void;
}

/** Never a fresh `[]` from a selector (zustand compares by reference). */
export const NO_DOCUMENTS: readonly SessionDocument[] = [];

export const useDocumentsStore = create<DocumentsState>()((set, get) => {
  const setLoadState = (sessionId: string, loadState: LoadState) => {
    set((state) => ({ loadStates: { ...state.loadStates, [sessionId]: loadState } }));
  };
  const loader = createKeyedLoader<string, SessionDocument[]>({
    key: (sessionId) => sessionId,
    fetch: (sessionId) => api.listDocuments(sessionId),
    stateOf: (sessionId) => get().loadStates[sessionId],
    onStart: (sessionId) => {
      setLoadState(sessionId, "loading");
    },
    onLoad: (sessionId, documents) => {
      set((state) => ({ lists: { ...state.lists, [sessionId]: documents } }));
      setLoadState(sessionId, "loaded");
    },
    onFail: (sessionId, error) => {
      console.warn("cannot list the session's documents", error);
      setLoadState(sessionId, "failed");
    },
  });

  return {
    lists: {},
    loadStates: {},
    unseen: {},
    inView: null,
    shown: {},
    wantsFocus: false,
    paneWantsFocus: null,
    openRequest: null,
    home: null,
    load: loader.loadInTurn,
    apply: ({ sessionId, added }) => {
      if (get().loadStates[sessionId] !== undefined) void loader.loadInTurn(sessionId);
      if (added.length === 0) return;
      set((state) => {
        if (state.inView === sessionId) return state;
        const unseen = [...new Set([...(state.unseen[sessionId] ?? []), ...added])];
        return { unseen: { ...state.unseen, [sessionId]: unseen } };
      });
    },
    setInView: (sessionId) => {
      set((state) => ({ inView: sessionId, unseen: sessionId === null ? state.unseen : omitKey(state.unseen, sessionId) }));
    },
    setShown: (sessionId, shown) => {
      set((state) => ({ shown: shown === null ? omitKey(state.shown, sessionId) : { ...state.shown, [sessionId]: shown } }));
    },
    forget: (sessionId) => {
      loader.forget(sessionId);
      set((state) => ({
        lists: omitKey(state.lists, sessionId),
        loadStates: omitKey(state.loadStates, sessionId),
        unseen: omitKey(state.unseen, sessionId),
        shown: omitKey(state.shown, sessionId),
        openRequest: state.openRequest?.sessionId === sessionId ? null : state.openRequest,
      }));
    },
  };
});

onSessionClosed((sessionId) => {
  useDocumentsStore.getState().forget(sessionId);
});

/** A session's documents as listed last (live). */
export function useSessionDocuments(sessionId: string): readonly SessionDocument[] {
  return useDocumentsStore((s) => s.lists[sessionId] ?? NO_DOCUMENTS);
}

/** The document a session's pane shows, as listed last (as it was opened while it is not listed). */
export function useShownDocument(sessionId: string): ShownDocument | null {
  const shown = useDocumentsStore((s) => s.shown[sessionId]);
  const documents = useSessionDocuments(sessionId);
  if (!shown) return null;
  return { ...shown, document: documentAt(documents, shown.document.path) ?? shown.document };
}
