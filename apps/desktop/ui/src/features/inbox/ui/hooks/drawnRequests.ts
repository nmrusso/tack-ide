import { useLayoutEffect, type RefObject } from "react";
import type { RequestKey } from "@/features/inbox/domain/requests";

/** Each request the list shows right now, by its item: whatever takes an item away takes it out of here. */
const drawn = new Map<RequestKey, HTMLElement>();

/** The item of request `key` counts as drawn while `item` is in the window. */
export function useDrawnRequest(key: RequestKey, item: RefObject<HTMLElement | null>): void {
  useLayoutEffect(() => {
    const element = item.current;
    if (!element) return;
    drawn.set(key, element);
    return () => {
      if (drawn.get(key) === element) drawn.delete(key);
    };
  }, [key, item]);
}

/**
 * Whether the user has request `key` in front of them, so that a key may answer it: drawn, and at
 * least partly inside the scrolled `list`. One scrolled out is brought back, for the next press.
 */
export function bringRequestInView(key: RequestKey, list: HTMLElement | null): boolean {
  const item = drawn.get(key);
  if (!item || !list?.contains(item)) return false;
  const shown = list.getBoundingClientRect();
  const { top, bottom } = item.getBoundingClientRect();
  if (bottom >= shown.top && top <= shown.bottom) return true;
  item.scrollIntoView({ block: "nearest" });
  return false;
}
