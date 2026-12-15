import { act } from "@testing-library/react";
import { useSyncExternalStore } from "react";

/**
 * Parts of the composed app that a test breaks while they show, as code no limit foresaw would: a
 * mocked component calls `useMayFail(part)` before drawing the real one.
 */
const broken = new Set<string>();
const listeners = new Set<() => void>();

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
};

const change = (apply: () => void) => {
  act(() => {
    apply();
    for (const listener of [...listeners]) listener();
  });
};

/** Throws while `part` is broken; breaking it draws the component again. */
export function useMayFail(part: string): void {
  if (useSyncExternalStore(subscribe, () => broken.has(part))) throw new Error(`cannot draw the ${part}`);
}

export function breakPart(part: string): void {
  change(() => broken.add(part));
}

/** Every part draws again once its boundary tries. */
export function mendParts(): void {
  change(() => {
    broken.clear();
  });
}
