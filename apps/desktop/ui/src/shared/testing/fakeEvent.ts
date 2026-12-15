/** One backend event of a fake API: what `listen` registered, fired by the test with `emit`. */
export interface FakeEvent<T> {
  /** Registers like Tauri's `listen`: one registration per call; resolves to its unlisten. */
  readonly listen: (listener: (payload: T) => void) => Promise<() => void>;
  /** Fires `payload` to every registration alive now. */
  readonly emit: (payload: T) => void;
  /** How many registrations are alive. */
  readonly listeners: () => number;
  /** Drops every registration (call in `beforeEach`). */
  readonly reset: () => void;
}

/** A fake backend event (TECHNICAL.md §5, "Backend events"): no bus, just the listeners a fake API holds. */
export function fakeEvent<T>(): FakeEvent<T> {
  const registrations = new Set<{ readonly listener: (payload: T) => void }>();
  return {
    listen: (listener) => {
      // A fresh entry per call: the same function may listen twice (StrictMode), as with Tauri.
      const registration = { listener };
      registrations.add(registration);
      return Promise.resolve(() => {
        registrations.delete(registration);
      });
    },
    emit: (payload) => {
      for (const { listener } of [...registrations]) listener(payload);
    },
    listeners: () => registrations.size,
    reset: () => {
      registrations.clear();
    },
  };
}
