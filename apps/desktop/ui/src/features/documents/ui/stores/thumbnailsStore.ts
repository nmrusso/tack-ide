import { create } from "zustand";
import { onSessionClosed } from "@/shared/lib/sessionClosed";
import { readDocument } from "../../adapters/documentsApi";
import { shrinkImage } from "../../adapters/thumbnail";
import type { SessionDocument } from "../../domain/types";

/** The box a thumbnail fits in, in image pixels: twice the size it shows at, for dense screens. */
const BOX = { width: 128, height: 96 };
/** How many pictures are read at once: each is whole in memory until its small copy is made. */
const AT_ONCE = 2;
/** How many small copies are kept, besides the ones of the rows in view. */
const KEPT = 60;

interface ThumbnailsState {
  /** Small copies by `thumbnailKey`, the one asked for last at the end. */
  readonly thumbnails: ReadonlyMap<string, string>;
  /** The pictures too large to have one: they are not read again. */
  readonly tooLarge: ReadonlySet<string>;
}

const keyPrefix = (sessionId: string) => `${sessionId}\n`;

/** A picture written again is another one. */
export function thumbnailKey(sessionId: string, document: SessionDocument): string {
  return `${keyPrefix(sessionId)}${document.lastAt ?? ""}\n${document.path}`;
}

/**
 * The thumbnails of the image rows in view (TECHNICAL.md §5, Documents): read few at a time, dropped
 * from the queue when their row leaves the view, and only the latest small copies stay in memory.
 */
export const useThumbnailsStore = create<ThumbnailsState>()(() => ({ thumbnails: new Map(), tooLarge: new Set() }));

interface ThumbnailRequest {
  /** `thumbnailKey` of the picture. */
  readonly key: string;
  readonly sessionId: string;
  readonly path: string;
}

/** The rows in view, by key: their pictures are wanted. */
const wanted = new Map<string, ThumbnailRequest>();
/** The ones to read, in order. */
let queue: ThumbnailRequest[] = [];
const reading = new Set<string>();

/** Leaves out the oldest copies beyond what is kept, never one in view. */
function bounded(thumbnails: ReadonlyMap<string, string>): ReadonlyMap<string, string> {
  let extra = [...thumbnails.keys()].filter((key) => !wanted.has(key)).length - KEPT;
  if (extra <= 0) return thumbnails;
  return new Map([...thumbnails].filter(([key]) => wanted.has(key) || extra-- <= 0));
}

async function read(request: ThumbnailRequest): Promise<void> {
  const { key, sessionId, path } = request;
  reading.add(key);
  try {
    const content = await readDocument(sessionId, path);
    if (content.kind !== "image" && content.kind !== "tooLarge") throw new Error(`no picture to show: ${content.kind}`);
    const small = content.kind === "image" ? await shrinkImage(content.data, BOX) : null;
    if (small === null) useThumbnailsStore.setState((state) => ({ tooLarge: new Set([...state.tooLarge, key]) }));
    else useThumbnailsStore.setState((state) => ({ thumbnails: bounded(new Map([...state.thumbnails, [key, small]])) }));
  } catch (error) {
    // Read again when its row comes back into view.
    console.warn("no thumbnail for a document", error);
  } finally {
    reading.delete(key);
    readNext();
  }
}

function readNext(): void {
  while (reading.size < AT_ONCE) {
    const next = queue.shift();
    if (!next) return;
    void read(next);
  }
}

/** A row's picture came into view: its thumbnail is read, if there is none. Returns what says it left. */
export function wantThumbnail(request: ThumbnailRequest): () => void {
  const { key } = request;
  wanted.set(key, request);
  const { thumbnails, tooLarge } = useThumbnailsStore.getState();
  const kept = thumbnails.get(key);
  if (kept !== undefined) {
    // Asked for last: it goes last.
    const others = new Map(thumbnails);
    others.delete(key);
    useThumbnailsStore.setState({ thumbnails: others.set(key, kept) });
  } else if (!tooLarge.has(key) && !reading.has(key)) {
    queue.push(request);
    readNext();
  }
  return () => {
    if (wanted.get(key) !== request) return;
    wanted.delete(key);
    queue = queue.filter((other) => other.key !== key);
  };
}

onSessionClosed((sessionId) => {
  const isOther = (key: string) => !key.startsWith(keyPrefix(sessionId));
  useThumbnailsStore.setState((state) => ({
    thumbnails: new Map([...state.thumbnails].filter(([key]) => isOther(key))),
    tooLarge: new Set([...state.tooLarge].filter(isOther)),
  }));
});
