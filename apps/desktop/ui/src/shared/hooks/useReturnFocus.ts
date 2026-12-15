import { useLayoutEffect, useMemo, useRef } from "react";

export interface ReturnFocus {
  /** The dialog content's `onCloseAutoFocus`: the focus goes back to where it was when it opened. */
  onCloseAutoFocus: (event: Event) => void;
  /** This opening ends in a choice that moves the keyboard itself: leave the focus alone on close. */
  forget: () => void;
}

interface Opening {
  /** What had the focus when the dialog opened (`null`: nothing did). */
  target: HTMLElement | null;
  restore: boolean;
  /** The dialog closed (or its owner unmounted): the next close event is the real one. */
  closed: boolean;
}

function focusedElement(): HTMLElement | null {
  const active = document.activeElement;
  return active instanceof HTMLElement && active !== document.body ? active : null;
}

/**
 * Where the keyboard goes when a dialog closes: back to what had the focus when it opened (the
 * terminal, usually), else `fallback` (nothing had it, or it is gone). It is taken while the dialog
 * opens, before the dialog moves the focus inside, and kept in the component, never in a store.
 * Works whether the owner stays mounted (`open` flips) or mounts per opening and unmounts on close.
 *
 * StrictMode-safe: a simulated remount keeps the first capture (the dialog holds the focus by then),
 * and a close event fired while the dialog is still open (a remounted focus scope) is ignored.
 */
export function useReturnFocus(open: boolean, fallback?: () => void): ReturnFocus {
  const opening = useRef<Opening | null>(null);
  const fallbackRef = useRef(fallback);
  /** Set by an unmount; a StrictMode remount right after it cancels it. */
  const unmounting = useRef(false);

  useLayoutEffect(() => {
    fallbackRef.current = fallback;
  });

  useLayoutEffect(() => {
    const current = opening.current;
    if (!open) {
      if (current) current.closed = true;
      return;
    }
    if (!current || current.closed) opening.current = { target: focusedElement(), restore: true, closed: false };
  }, [open]);

  useLayoutEffect(() => {
    unmounting.current = false;
    return () => {
      unmounting.current = true;
      // A real unmount: no remount comes before this runs (close events come a task later).
      queueMicrotask(() => {
        if (unmounting.current && opening.current) opening.current.closed = true;
      });
    };
  }, []);

  return useMemo<ReturnFocus>(
    () => ({
      onCloseAutoFocus: (event) => {
        event.preventDefault();
        const done = opening.current;
        if (!done?.closed) return;
        opening.current = null;
        if (!done.restore) return;
        if (done.target?.isConnected) done.target.focus();
        else fallbackRef.current?.();
      },
      forget: () => {
        if (opening.current) opening.current.restore = false;
      },
    }),
    [],
  );
}
