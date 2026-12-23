import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const setZoom = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/webview", () => ({ getCurrentWebview: () => ({ setZoom }) }));

/** The window's width in its own pixels, and the monitor's pixel ratio. */
let width: number;
let density: number;

const define = (name: "innerWidth" | "devicePixelRatio", get: () => number) => {
  Object.defineProperty(window, name, { configurable: true, get });
};

/** A webview: a new zoom shrinks the page's CSS pixels and resizes it; `countsZoom`: its pixel ratio says so. */
function webview(countsZoom: boolean, zoom = 1) {
  define("innerWidth", () => Math.round(width / zoom));
  define("devicePixelRatio", () => (countsZoom ? density * zoom : density));
  setZoom.mockReset().mockImplementation((factor: number) => {
    if (factor !== zoom) {
      zoom = factor;
      window.dispatchEvent(new Event("resize"));
    }
    return Promise.resolve();
  });
}

/** The module as a new page loads it. */
async function freshAdapter() {
  vi.resetModules();
  return (await import("./webviewZoom")).setWebviewZoom;
}

const original = (["innerWidth", "devicePixelRatio"] as const).map((name) => [name, Object.getOwnPropertyDescriptor(window, name)] as const);

beforeEach(() => {
  sessionStorage.clear();
  width = 1200;
  density = 1;
});

afterEach(() => {
  for (const [name, descriptor] of original) if (descriptor) Object.defineProperty(window, name, descriptor);
});

describe("the webview's zoom (S4)", () => {
  it("leaves the pixel ratio alone where the engine counts the zoom in it", async () => {
    webview(true);
    const setWebviewZoom = await freshAdapter();
    await setWebviewZoom(1.5);
    expect(setZoom).toHaveBeenCalledWith(1.5);
    expect(window.devicePixelRatio).toBe(1.5);
    await setWebviewZoom(2);
    expect(window.devicePixelRatio).toBe(2);
  });

  it("counts the zoom in the pixel ratio where the engine does not, before the page hears of the change", async () => {
    webview(false);
    const setWebviewZoom = await freshAdapter();
    const heard: number[] = [];
    const listen = () => heard.push(window.devicePixelRatio);
    window.addEventListener("resize", listen);

    await setWebviewZoom(1.5);
    await setWebviewZoom(0.8);
    // Another monitor, twice as dense.
    density = 2;
    expect(window.devicePixelRatio).toBe(1.6);
    await setWebviewZoom(1);
    window.removeEventListener("resize", listen);

    expect(heard).toEqual([1.5, 0.8, 2]);
  });

  describe("after a page reload", () => {
    /** The page goes; the webview stays, at the zoom it had (`kept`) or back at none. */
    function reload(countsZoom: boolean, kept: number) {
      for (const [name, descriptor] of original) if (descriptor) Object.defineProperty(window, name, descriptor);
      webview(countsZoom, kept);
      return freshAdapter();
    }

    it.each([1.5, 1])("still counts the zoom where the engine does not (the webview came back at %s)", async (kept) => {
      webview(false);
      await (await freshAdapter())(1.5);

      const setWebviewZoom = await reload(false, kept);
      await setWebviewZoom(1.5);
      expect(window.devicePixelRatio).toBe(1.5);
      await setWebviewZoom(2);
      expect(window.devicePixelRatio).toBe(2);
      await setWebviewZoom(1);
      expect(window.devicePixelRatio).toBe(1);
    });

    it("never counts it twice where the engine does, whatever width the window takes", async () => {
      webview(true);
      await (await freshAdapter())(1.5);

      await (await reload(true, 1.5))(1.5);
      width = 800;
      window.dispatchEvent(new Event("resize"));

      expect(window.devicePixelRatio).toBe(1.5);
    });
  });

  it("does not take the window's own resize for the zoom", async () => {
    webview(false);
    const zoomNow = setZoom.getMockImplementation() as (factor: number) => Promise<void>;
    setZoom.mockImplementation((factor: number) => {
      width = 900;
      window.dispatchEvent(new Event("resize"));
      expect(window.devicePixelRatio).toBe(1);
      width = 1200;
      return zoomNow(factor);
    });
    await (await freshAdapter())(1.5);
    expect(window.devicePixelRatio).toBe(1.5);
  });
});
