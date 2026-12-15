import { useCallback, useRef, useState } from "react";

export interface AsyncSubmit<E> {
  /** A task is on its way. */
  busy: boolean;
  /** Why the last task (or a check before it) refused; `null` when nothing did. */
  error: E | null;
  /** Sets or clears the error (a check before sending, an edit that makes it stale). */
  setError: (error: E | null) => void;
  /**
   * Runs `task` (resolving to a refusal, or `null` when done) unless one is on its way: busy
   * meanwhile, a refusal is kept as `error`, success calls `onDone` (the form usually closes, so it
   * stays busy until it does).
   */
  run: (task: () => Promise<E | null>, onDone?: () => void) => void;
}

/** A form's send: busy while it runs, its refusal as an error (`initialError` before any), one at a time. */
export function useAsyncSubmit<E>(initialError: E | null = null): AsyncSubmit<E> {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<E | null>(initialError);
  // The state lags one render behind a double click; the ref does not.
  const running = useRef(false);

  const run = useCallback((task: () => Promise<E | null>, onDone?: () => void) => {
    if (running.current) return;
    running.current = true;
    setBusy(true);
    setError(null);
    void task().then((refused) => {
      running.current = false;
      if (refused === null) {
        onDone?.();
        return;
      }
      setBusy(false);
      setError(refused);
    });
  }, []);

  return { busy, error, setError, run };
}
