import { useEffect, useRef, useState } from "react";

/** How long what a preview depends on must rest before the preview is asked again. */
export const PREVIEW_DELAY_MS = 250;

/**
 * Where a debounced request stands. `data` is the last answer that arrived (for any key): it stays
 * while the next key is read and through a failure, so a preview does not blink.
 */
export type DebouncedRequest<T> =
  | { status: "idle"; data: null; error: null }
  | { status: "loading"; data: T | null; error: null }
  | { status: "ready"; data: T; error: null }
  | { status: "error"; data: T | null; error: unknown };

/** The last read that ended: which key it answered and how. */
type Outcome<T> = { key: string; last: T | null } & ({ failed: false; value: T } | { failed: true; error: unknown });

const IDLE = { status: "idle", data: null, error: null } as const;

/**
 * Reads `fetch()` once `key` has stayed the same for `delayMs`; `key: null` reads nothing. `key` is
 * the request's identity (what it depends on, as text): a new `fetch` closure with the same key is
 * not a new request, and the latest closure is the one called. A request whose key changed before it
 * answered is stale: its answer, or failure, is dropped.
 */
export function useDebouncedRequest<T>(
  key: string | null,
  fetch: () => Promise<T>,
  delayMs: number,
): DebouncedRequest<T> {
  const [outcome, setOutcome] = useState<Outcome<T> | null>(null);
  const latestFetch = useRef(fetch);
  useEffect(() => {
    latestFetch.current = fetch;
  });

  useEffect(() => {
    if (key === null) return;
    let stale = false;
    const timer = setTimeout(() => {
      // A `fetch` that throws at once fails like one that rejects.
      Promise.resolve()
        .then(() => latestFetch.current())
        .then(
          (value) => {
            if (!stale) setOutcome({ key, last: value, failed: false, value });
          },
          (error: unknown) => {
            if (!stale) setOutcome((previous) => ({ key, last: previous?.last ?? null, failed: true, error }));
          },
        );
    }, delayMs);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  }, [key, delayMs]);

  if (key === null) return IDLE;
  if (outcome?.key !== key) return { status: "loading", data: outcome?.last ?? null, error: null };
  if (outcome.failed) return { status: "error", data: outcome.last, error: outcome.error };
  return { status: "ready", data: outcome.value, error: null };
}
