/**
 * Keyed async resources (TECHNICAL.md §5): what several stores read from the backend per key (a
 * session, a scope, a root, a place). One loader keeps the rules they share: only the latest read of
 * a key writes its answer, `ensure` joins a read in flight instead of starting another, and a key
 * that was forgotten (or whose store was reset) drops the answer of a read still running.
 *
 * The answers and the load states live in the store's own state (reset with `getInitialState()`);
 * the loader only keeps which read of each key is the latest.
 */

/** Where a key's read stands; a key with no state was never asked for, or was forgotten. */
export type LoadState = "loading" | "loaded" | "failed";

export interface KeyedLoaderOptions<A, V> {
  /** The key `arg`'s answer is kept under. */
  key: (arg: A) => string;
  /** Reads `arg` from the backend. */
  fetch: (arg: A) => Promise<V>;
  /** The key's load state, as the store keeps it; `undefined` when it has none. */
  stateOf: (key: string) => LoadState | undefined;
  /** A read starts: the store records it, so the key has a state from now on. */
  onStart: (key: string, arg: A) => void;
  /** The latest read of the key answered. */
  onLoad: (key: string, value: V, arg: A) => void;
  /** The latest read of the key failed (or `onLoad` threw on its answer). */
  onFail: (key: string, error: unknown, arg: A) => void;
}

export interface KeyedLoader<A> {
  /** Reads `arg` (again): an older read of its key still running no longer writes its answer. */
  load: (arg: A) => Promise<void>;
  /** Reads `arg` unless its key has a state: a read in flight is joined, a done one (even failed) kept. */
  ensure: (arg: A) => Promise<void>;
  /** Reads `arg` again only when its key has a state (a change for something never asked is ignored). */
  refresh: (arg: A) => Promise<void>;
  /**
   * Reads `arg` again without ever having two reads of its key at once: with one running, it starts
   * when that one ends, once for all who ask meanwhile, for the last `arg` asked. For reads that cost
   * and news that come faster than they answer.
   */
  loadInTurn: (arg: A) => Promise<void>;
  /** Drops `key`: a read of it still running no longer writes its answer. The store drops its state. */
  forget: (key: string) => void;
}

export function createKeyedLoader<A, V>(options: KeyedLoaderOptions<A, V>): KeyedLoader<A> {
  const { key: keyOf, fetch, stateOf, onStart, onLoad, onFail } = options;
  /** One counter for every key, so a forgotten key's next read never reuses an old ticket. */
  let tickets = 0;
  /** The latest read of each key still running. */
  const inFlight = new Map<string, { ticket: number; done: Promise<void> }>();

  /** What to read when the running read of each key ends (`loadInTurn`). */
  const due = new Map<string, A>();

  /** A read ended: whether it may write its answer (it is the key's latest and the key still has a state). */
  const settle = (key: string, ticket: number): boolean => {
    if (inFlight.get(key)?.ticket !== ticket) return false;
    inFlight.delete(key);
    return stateOf(key) !== undefined;
  };

  const load = (arg: A): Promise<void> => {
    const key = keyOf(arg);
    tickets += 1;
    const ticket = tickets;
    onStart(key, arg);
    // Registered before `fetch` runs, so even one that throws at once settles as this read.
    const read = { ticket, done: Promise.resolve() };
    inFlight.set(key, read);
    read.done = (async () => {
      let value: V;
      try {
        value = await fetch(arg);
      } catch (error) {
        if (settle(key, ticket)) onFail(key, error, arg);
        return;
      }
      if (!settle(key, ticket)) return;
      try {
        onLoad(key, value, arg);
      } catch (error) {
        // An answer the store cannot take (not the shape it expects) counts as a failed read.
        onFail(key, error, arg);
      }
    })();
    return read.done;
  };

  const loadInTurn = async (arg: A): Promise<void> => {
    const key = keyOf(arg);
    const running = inFlight.get(key);
    if (!running) return load(arg);
    due.set(key, arg);
    await running.done;
    const next = due.get(key);
    if (next === undefined) return inFlight.get(key)?.done;
    due.delete(key);
    return load(next);
  };

  return {
    load,
    loadInTurn,
    ensure: (arg) => {
      const key = keyOf(arg);
      if (stateOf(key) === undefined) return load(arg);
      return inFlight.get(key)?.done ?? Promise.resolve();
    },
    refresh: (arg) => (stateOf(keyOf(arg)) === undefined ? Promise.resolve() : load(arg)),
    forget: (key) => {
      due.delete(key);
      inFlight.delete(key);
    },
  };
}

/** Who holds each key (session ids): a key nobody holds any more can be forgotten. */
export type Holders = Readonly<Record<string, readonly string[]>>;

/** `holders` with `holder` holding `key` too (the same record when it already does). */
export function holdKey(holders: Holders, key: string, holder: string): Holders {
  const current = holders[key] ?? [];
  if (current.includes(holder)) return holders;
  return { ...holders, [key]: [...current, holder] };
}

/** `holders` without `holder`, and the keys nobody holds any more (`freed`). */
export function releaseHolder(holders: Holders, holder: string): { holders: Holders; freed: string[] } {
  const freed: string[] = [];
  let changed = false;
  const kept: Record<string, readonly string[]> = {};
  for (const [key, list] of Object.entries(holders)) {
    if (!list.includes(holder)) {
      kept[key] = list;
      continue;
    }
    changed = true;
    const rest = list.filter((other) => other !== holder);
    if (rest.length === 0) freed.push(key);
    else kept[key] = rest;
  }
  return { holders: changed ? kept : holders, freed };
}
