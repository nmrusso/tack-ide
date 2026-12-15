/**
 * How every backend command rejects (TECHNICAL.md §5): `{ kind, message }`, the kind one of the
 * module's error kinds. Each feature's adapter builds its guard here; its UI keeps failures as
 * `UiError` and words them by kind.
 */
export interface CommandError<K extends string = string> {
  kind: K;
  message: string;
}

/** A failure as the UI keeps it: the backend's kind, or `unexpected` when IPC broke. */
export interface UiError<K extends string = string> {
  kind: K | "unexpected";
  message: string;
}

/** A guard recognizing one module's rejections. */
export type CommandErrorGuard<K extends string> = (error: unknown) => error is CommandError<K>;

/**
 * The guard of a module whose rejections have the kinds `kinds` (every kind of the union, so a kind
 * the backend adds fails to compile until it is listed here).
 */
export function isCommandError<K extends string>(kinds: Readonly<Record<K, true>>): CommandErrorGuard<K> {
  return (error: unknown): error is CommandError<K> =>
    typeof error === "object" &&
    error !== null &&
    "kind" in error &&
    typeof error.kind === "string" &&
    Object.hasOwn(kinds, error.kind) &&
    "message" in error &&
    typeof error.message === "string";
}

/** A rejection as a `UiError`: the backend's kind and message, else `unexpected` (logged as `<what> failed`). */
export function toUiError<K extends string>(guard: CommandErrorGuard<K>, error: unknown, what: string): UiError<K> {
  if (guard(error)) return { kind: error.kind, message: error.message };
  console.warn(`${what} failed`, error);
  return { kind: "unexpected", message: String(error) };
}
