import { useEffect, useRef } from "react";
import { subscribeUntilEnded, type SharedSubscription, type Subscribe } from "@/shared/lib/subscription";

export type { SharedSubscription, Subscribe } from "@/shared/lib/subscription";

function warn(error: unknown): void {
  console.warn("cannot subscribe to backend events", error);
}

/**
 * Keeps a backend subscription while mounted (TECHNICAL.md §5): `subscribe` resolves to its
 * unsubscribe function (Tauri `listen`); one that resolves after unmount is unsubscribed right away.
 * `null` subscribes to nothing. It subscribes again when `key` changes; otherwise once per mount,
 * calling the latest `subscribe`, so it may close over fresh values.
 */
export function useSubscription(subscribe: Subscribe | null, key: unknown = null): void {
  const latest = useRef(subscribe);
  useEffect(() => {
    latest.current = subscribe;
  });
  const enabled = subscribe !== null;
  useEffect(() => {
    const current = latest.current;
    if (!enabled || current === null) return;
    return subscribeUntilEnded(current, warn);
  }, [enabled, key]);
}

/**
 * Holds a subscription several components share while mounted and `enabled`: it listens once for
 * all of them and stops when the last one goes.
 */
export function useSharedSubscription(shared: SharedSubscription, enabled = true): void {
  useEffect(() => {
    if (!enabled) return;
    return shared.hold();
  }, [shared, enabled]);
}
