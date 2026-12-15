import { create } from "zustand";
import type { CatalogErrorKind } from "@/bindings";
import * as api from "@/features/catalog/adapters/catalogApi";
import type { CatalogChange, CatalogDocument, CatalogItem } from "@/features/catalog/domain/types";
import { toUiError, type UiError } from "@/shared/adapters/commandError";
import { omitKey } from "@/shared/lib/records";
import { createKeyedLoader, holdKey, releaseHolder, type Holders, type LoadState } from "@/shared/lib/resource";
import { onSessionClosed } from "@/shared/lib/sessionClosed";

/** A backend failure as the UI keeps it: its kind (or `unexpected` when IPC broke) and message. */
export type CatalogError = UiError<CatalogErrorKind>;

/** One root's catalog (`""` = no root: the user's, the plugins' and Codex's only). */
export interface CatalogEntry {
  status: "loading" | "ready" | "error";
  /** The last listing (kept while it is read again). */
  items: CatalogItem[];
  error: CatalogError | null;
}

/** The item whose file is shown. */
interface OpenItem {
  path: string;
  status: "loading" | "ready" | "error";
  /** The last read (kept while it is read again). */
  document: CatalogDocument | null;
  error: CatalogError | null;
}

interface CatalogState {
  entries: Readonly<Record<string, CatalogEntry>>;
  /** The sessions each root was listed for: a root only closed sessions used is forgotten. */
  holders: Holders;
  /** How many panels follow each root now: a followed root is kept until the panel leaves it. */
  followed: Readonly<Record<string, number>>;
  /** The followed folders cannot be watched: the list does not update by itself. */
  watchFailed: boolean;
  openItem: OpenItem | null;
  /**
   * Lists `root`'s catalog (again) for `sessionId`'s work context (`null`: no session); what was
   * listed shows meanwhile.
   */
  load: (root: string | null, sessionId?: string | null) => Promise<void>;
  /** Lists `root`'s catalog and follows its folders (and the user's). */
  follow: (root: string | null, sessionId?: string | null) => Promise<void>;
  /** Stops following `root`'s own folders; a root only closed sessions used is forgotten then. */
  unfollow: (root: string | null) => void;
  /** `catalog-changed`: lists again the root it names (every listed one for the user's), then the open item. */
  handleChanged: (change: CatalogChange) => void;
  /** Reads an item's file and shows it. */
  showItem: (path: string) => Promise<void>;
  hideItem: () => void;
  /** A session closed: the roots only it was listed for go (one a panel follows, once it leaves it). */
  forget: (sessionId: string) => void;
}

const LOADING: CatalogEntry = { status: "loading", items: [], error: null };

const keyOf = (root: string | null) => root ?? "";

/** The user's catalog (no root): every context uses it, it is never forgotten. */
const USER_KEY = keyOf(null);

const LOAD_STATES: Record<CatalogEntry["status"], LoadState> = { loading: "loading", ready: "loaded", error: "failed" };

function toError(error: unknown, what: string): CatalogError {
  return toUiError(api.isCatalogCommandError, error, `catalog: ${what}`);
}

/** `root`'s catalog as last listed (loading when never asked). */
export function catalogOf(state: Pick<CatalogState, "entries">, root: string | null): CatalogEntry {
  return state.entries[keyOf(root)] ?? LOADING;
}

export const useCatalogStore = create<CatalogState>()((set, get) => {
  /** Only the latest read of the open item may write its answer. */
  let reading = 0;

  const setEntry = (key: string, entry: CatalogEntry) => {
    set((state) => ({ entries: { ...state.entries, [key]: entry } }));
  };

  const loader = createKeyedLoader<string | null, CatalogItem[]>({
    key: keyOf,
    fetch: (root) => api.listCatalog(root),
    stateOf: (key) => {
      const entry = get().entries[key];
      return entry && LOAD_STATES[entry.status];
    },
    onStart: (key) => {
      if (!get().entries[key]) setEntry(key, LOADING);
    },
    onLoad: (key, items) => {
      setEntry(key, { status: "ready", items, error: null });
    },
    onFail: (key, error) => {
      setEntry(key, { status: "error", items: [], error: toError(error, "listing") });
    },
  });

  /** Drops a root's listing and what was kept about it. */
  const drop = (key: string) => {
    loader.forget(key);
    set((state) => ({
      entries: omitKey(state.entries, key),
      holders: omitKey(state.holders, key),
      followed: omitKey(state.followed, key),
    }));
  };

  /** Remembers that `sessionId` uses `root` (nothing without a session, nor for the user's catalog). */
  const hold = (root: string | null, sessionId: string | null | undefined) => {
    const key = keyOf(root);
    if (sessionId == null || key === USER_KEY) return;
    set((state) => ({ holders: holdKey(state.holders, key, sessionId) }));
  };

  /** Whether the root was used by sessions that all closed (and no session uses it now). */
  const isOrphan = (key: string) => get().holders[key]?.length === 0;

  const load = (root: string | null, sessionId?: string | null) => {
    hold(root, sessionId);
    return loader.load(root);
  };

  const readItem = async (path: string) => {
    reading += 1;
    const ticket = reading;
    try {
      const document = await api.readCatalogItem(path);
      if (ticket !== reading || get().openItem?.path !== path) return;
      set({ openItem: { path, status: "ready", document, error: null } });
    } catch (error) {
      if (ticket !== reading || get().openItem?.path !== path) return;
      set((state) => ({
        openItem: { path, status: "error", document: state.openItem?.document ?? null, error: toError(error, `reading ${path}`) },
      }));
    }
  };

  return {
    entries: {},
    holders: {},
    followed: {},
    watchFailed: false,
    openItem: null,
    load,
    follow: async (root, sessionId) => {
      const key = keyOf(root);
      set((state) => ({ followed: { ...state.followed, [key]: (state.followed[key] ?? 0) + 1 } }));
      const listing = load(root, sessionId);
      try {
        await api.watchCatalog(root);
        set({ watchFailed: false });
      } catch (error) {
        toError(error, "watching");
        set({ watchFailed: true });
      }
      await listing;
    },
    unfollow: (root) => {
      const key = keyOf(root);
      const following = (get().followed[key] ?? 0) - 1;
      set((state) => ({
        followed: following > 0 ? { ...state.followed, [key]: following } : omitKey(state.followed, key),
      }));
      if (following <= 0 && isOrphan(key)) drop(key);
      if (root === null) return;
      api.unwatchCatalog(root).catch((error: unknown) => {
        toError(error, "unwatching");
      });
    },
    handleChanged: (change) => {
      const keys = change.root == null ? Object.keys(get().entries) : [keyOf(change.root)];
      const listed = keys.filter((key) => key in get().entries);
      if (listed.length === 0) return;
      void Promise.all(listed.map((key) => load(key === "" ? null : key))).then(() => {
        const open = get().openItem;
        if (open) return readItem(open.path);
      });
    },
    showItem: async (path) => {
      set({ openItem: { path, status: "loading", document: null, error: null } });
      await readItem(path);
    },
    hideItem: () => {
      reading += 1;
      set({ openItem: null });
    },
    forget: (sessionId) => {
      const { holders, freed } = releaseHolder(get().holders, sessionId);
      set({ holders });
      for (const key of freed) {
        // A panel still shows it: kept (marked as nobody's) until the panel leaves it.
        if ((get().followed[key] ?? 0) > 0) set((state) => ({ holders: { ...state.holders, [key]: [] } }));
        else drop(key);
      }
    },
  };
});

onSessionClosed((sessionId) => {
  useCatalogStore.getState().forget(sessionId);
});
