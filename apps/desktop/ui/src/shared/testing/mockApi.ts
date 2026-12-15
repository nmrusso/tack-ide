import { vi } from "vitest";

type Fakes<M> = { [K in keyof M]?: M[K] };

/** Command-error guards stay real: tests reject with the backend's error shape and the app checks it. */
const GUARD = /^is[A-Z]\w*CommandError$/;

/**
 * A mocked API module for a `vi.mock(path, factory)` factory, built from the real one: every function
 * becomes a `vi.fn` running its fake from `fakes` (bare, like an automock, without one), except the
 * command-error guards and the names in `real`, which keep the module's own code. A test may override
 * any of them; `resetMocks` puts the fakes back.
 */
export function mockApi<M extends object>(actual: M, fakes: Fakes<M> = {}, real: readonly (keyof M & string)[] = []): M {
  const mocked: Record<string, unknown> = {};
  const fakeOf = fakes as Record<string, unknown>;
  for (const [name, value] of Object.entries(actual)) {
    const keep = typeof value !== "function" || GUARD.test(name) || (real as readonly string[]).includes(name);
    const fake = fakeOf[name];
    mocked[name] = keep ? value : typeof fake === "function" ? vi.fn(fake as (...args: unknown[]) => unknown) : vi.fn();
  }
  return mocked as M;
}

/** A command that rejects as the backend does: an `Error` carrying `{ kind, …fields }`. */
export function rejectWith(kind: string, fields: Record<string, unknown> = {}): Promise<never> {
  return Promise.reject(Object.assign(new Error(kind), { kind, ...fields }));
}

/** Puts every `vi.fn` of a mocked module back on the fake it was made with (call in `beforeEach`). */
export function resetMocks(mocked: object | null): void {
  if (mocked === null) return;
  for (const fn of Object.values(mocked)) {
    if (vi.isMockFunction(fn)) fn.mockReset();
  }
}

/** The two halves of an API module's fake: the `vi.mock` factory and the reset for `beforeEach`. */
export interface ApiFake<M> {
  /** For `vi.mock(path, async (importOriginal) => …mock(importOriginal))`. */
  readonly mock: (importOriginal: <T>() => Promise<T>) => Promise<M>;
  /** Every call of the module made by `mock` back on its fake (call in `beforeEach`). */
  readonly reset: () => void;
}

/** An API module's fake made by `mockApi` (see there), with the reset that puts it back. */
export function apiFake<M extends object>(fakes: Fakes<M>, real: readonly (keyof M & string)[] = []): ApiFake<M> {
  let mocked: M | null = null;
  return {
    mock: async (importOriginal) => {
      mocked = mockApi(await importOriginal<M>(), fakes, real);
      return mocked;
    },
    reset: () => {
      resetMocks(mocked);
    },
  };
}
