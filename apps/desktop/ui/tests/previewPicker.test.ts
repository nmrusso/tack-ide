/**
 * The picker the app injects into every preview before the page's scripts
 * (`src-tauri/src/preview_picker.js`): the page cannot replace or change what the app starts.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { UI_SRC } from "./sourceTree";

const SCRIPT = path.resolve(UI_SRC, "../../src-tauri/src/preview_picker.js");

interface Picker {
  start: (mode: string) => void;
  stop: () => void;
  isActive: () => boolean;
}

function inject() {
  // As the webview does: the whole file, in the page's own scope.
  window.eval(readFileSync(SCRIPT, "utf8"));
}

function picker(): Picker {
  return Reflect.get(window, "__tackPicker") as Picker;
}

describe("the preview's picker", () => {
  beforeAll(inject);

  it("starts and stops when the app asks, again and again", () => {
    for (const mode of ["element", "region"]) {
      picker().start(mode);
      expect(picker().isActive()).toBe(true);
      picker().stop();
      expect(picker().isActive()).toBe(false);
    }
  });

  it("is not replaced, changed or removed by the page", () => {
    const original = picker();
    const start = original.start;

    expect(Reflect.set(window, "__tackPicker", { start: vi.fn() })).toBe(false);
    expect(Reflect.deleteProperty(window, "__tackPicker")).toBe(false);
    expect(Reflect.defineProperty(window, "__tackPicker", { value: null })).toBe(false);
    expect(Reflect.set(original, "start", vi.fn())).toBe(false);

    expect(picker()).toBe(original);
    expect(picker().start).toBe(start);
  });

  it("is injected once per page", () => {
    const original = picker();

    expect(inject).not.toThrow();

    expect(picker()).toBe(original);
  });
});
