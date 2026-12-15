import type { StoreApi } from "zustand";

/** Every zustand store created in this test file (`setup.ts` routes `create` through `trackStore`). */
const stores = new Set<StoreApi<unknown>>();

/** Remembers `store` so `resetStores()` can put it back. Returns it unchanged. */
export function trackStore<S>(store: S): S {
  stores.add(store as StoreApi<unknown>);
  return store;
}

/**
 * Puts every zustand store back to the state it was created with. `setup.ts` runs it before every
 * test; a test calls it itself only to start over midway. Stores keep what outlives a reset in their
 * state, or in closure state that a reset makes harmless (a keyed loader drops the answer of a read
 * whose key has no state any more), so no store needs a reset of its own.
 */
export function resetStores(): void {
  for (const store of stores) store.setState(store.getInitialState(), true);
}
