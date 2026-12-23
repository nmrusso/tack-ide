import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach, beforeEach, vi } from "vitest";
import { setPathStyle } from "@/shared/lib/paths";
import { setKeyPlatform } from "@/shared/shortcuts";
import { resetStores } from "./resetStores";

// Every store goes through `trackStore`, so `resetStores()` can put them all back.
vi.mock("zustand", async (importOriginal) => {
  const actual = await importOriginal<typeof import("zustand")>();
  const { trackStore } = await import("./resetStores");
  // `create(initializer)` and the curried `create<T>()(initializer)` both end in a tracked store.
  const made = (initializer: unknown): unknown => trackStore<unknown>(Reflect.apply(actual.create, undefined, [initializer]));
  const create = (initializer?: unknown): unknown => (initializer === undefined ? made : made(initializer));
  return { ...actual, create };
});

// i18n starts in `app/testing/setup.ts` (the catalogs belong to the composition root).
beforeEach(() => {
  // Every test starts from every store's initial state: no store has a reset of its own.
  resetStores();
  // And with Linux's keys, whatever the machine running the tests: a test of macOS's sets them.
  setKeyPlatform("pc");
  // And with POSIX paths: a test of Windows' sets them.
  setPathStyle("posix");
  // And on a dark page, as index.html starts: a test of the light theme changes it.
  document.documentElement.className = "dark";
});

afterEach(() => {
  cleanup();
});

// jsdom lacks what Radix's Select uses to open its list and scroll to the chosen option.
Object.assign(Element.prototype, {
  scrollIntoView: () => undefined,
  hasPointerCapture: () => false,
  releasePointerCapture: () => undefined,
});

// jsdom has no canvas: xterm's WebGL probe gets "no context", as on a machine without a GPU, instead
// of jsdom printing "not implemented" for every terminal.
Object.defineProperty(HTMLCanvasElement.prototype, "getContext", { configurable: true, value: () => null });
