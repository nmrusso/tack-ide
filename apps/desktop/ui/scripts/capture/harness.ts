/**
 * What the capture scenarios drive: the demo served by Vite (`demo.html`), a headless Chromium page
 * on it, a drawn pointer (headless screenshots have none), and a recorder for the flows.
 * Nothing opens a window and nothing touches the real app's data: the page talks only to the demo's
 * fake backend.
 */
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import type { Browser, CDPSession, Page } from "playwright-core";
import { createServer, type ViteDevServer } from "vite";

export const UI_ROOT = path.resolve(import.meta.dirname, "../..");

/** The demo's dev server on a free port (never 1420, the app's own). */
export async function serveDemo(): Promise<{ server: ViteDevServer; url: string }> {
  const server = await createServer({
    root: UI_ROOT,
    configFile: path.join(UI_ROOT, "vite.config.ts"),
    server: { port: 14730, strictPort: false, hmr: false },
    logLevel: "warn",
  });
  await server.listen();
  const url = server.resolvedUrls?.local[0];
  if (!url) throw new Error("the demo server did not report its URL");
  return { server, url: `${url}demo.html` };
}

/** The pointer drawn over the page (and over the preview's iframe), with a ring on clicks. */
const POINTER_SCRIPT = `
(() => {
  const install = () => {
    if (document.getElementById("demo-pointer")) return;
    const pointer = document.createElement("div");
    pointer.id = "demo-pointer";
    pointer.style.cssText = "position:fixed;left:-40px;top:-40px;width:22px;height:22px;z-index:2147483647;pointer-events:none;transition:transform 120ms ease-out";
    pointer.innerHTML = '<svg width="22" height="22" viewBox="0 0 22 22"><path d="M3 2 L3 18 L7.5 14 L10.5 20.5 L13 19.3 L10 13 L16 13 Z" fill="#fff" stroke="#111" stroke-width="1.3" stroke-linejoin="round"/></svg>';
    const ring = document.createElement("div");
    ring.style.cssText = "position:fixed;width:34px;height:34px;margin:-17px 0 0 -17px;border-radius:50%;border:2px solid rgba(96,165,250,.9);z-index:2147483646;pointer-events:none;opacity:0;transform:scale(.3)";
    document.body.append(ring, pointer);
    window.__demoPointer = {
      move(x, y) { pointer.style.left = (x - 3) + "px"; pointer.style.top = (y - 2) + "px"; },
      click(x, y) {
        ring.style.left = x + "px"; ring.style.top = y + "px";
        ring.animate([{ opacity: 1, transform: "scale(.3)" }, { opacity: 0, transform: "scale(1.2)" }], { duration: 450, easing: "ease-out" });
        pointer.animate([{ transform: "scale(1)" }, { transform: "scale(.85)" }, { transform: "scale(1)" }], { duration: 200 });
      },
      hide() { pointer.style.left = "-40px"; },
    };
  };
  if (document.body) install(); else document.addEventListener("DOMContentLoaded", install);
})();
`;

export interface Point {
  x: number;
  y: number;
}

/** A page with a visible pointer: every move, click and drag goes through here. */
export class Driver {
  readonly page: Page;
  private at: Point = { x: 800, y: 500 };

  constructor(page: Page) {
    this.page = page;
  }

  static async open(browser: Browser, url: string, options: { width: number; height: number; scale: number }): Promise<Driver> {
    const context = await browser.newContext({
      viewport: { width: options.width, height: options.height },
      deviceScaleFactor: options.scale,
      colorScheme: "dark",
      reducedMotion: "no-preference",
    });
    await context.addInitScript(POINTER_SCRIPT);
    const page = await context.newPage();
    page.on("pageerror", (error) => {
      console.warn(`[page error] ${error.message}`);
    });
    page.on("console", (message) => {
      if (message.type() === "warning" && message.text().startsWith("[demo]")) console.warn(message.text());
    });
    // The preview's picks get a real snapshot of the marked element, as the app saves one.
    await page.exposeFunction("__demoCaptureRegion", async (rect: { x: number; y: number; width: number; height: number }) => {
      const png = await page.screenshot({ clip: rect, animations: "disabled" });
      return `data:image/png;base64,${png.toString("base64")}`;
    });
    await page.goto(url);
    await page.waitForSelector("#root > *");
    return new Driver(page);
  }

  async close(): Promise<void> {
    await this.page.context().close();
  }

  async wait(ms: number): Promise<void> {
    await this.page.waitForTimeout(ms);
  }

  /** Moves the pointer along a smooth path, `ms` long. */
  async moveTo(target: Point, ms = 450): Promise<void> {
    const from = this.at;
    const steps = Math.max(2, Math.round(ms / 16));
    for (let i = 1; i <= steps; i += 1) {
      const t = i / steps;
      const ease = t < 0.5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2;
      const x = from.x + (target.x - from.x) * ease;
      const y = from.y + (target.y - from.y) * ease;
      await this.page.mouse.move(x, y);
      await this.page.evaluate(([px, py]) => {
        (window as unknown as { __demoPointer?: { move: (a: number, b: number) => void } }).__demoPointer?.move(px, py);
      }, [x, y] as const);
    }
    this.at = target;
  }

  /** The centre of what `selector` (a locator) shows. */
  async centerOf(locator: ReturnType<Page["locator"]>): Promise<Point> {
    await locator.waitFor({ state: "visible" });
    const box = await locator.boundingBox();
    if (!box) throw new Error(`no box for ${locator.toString()}`);
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
  }

  async click(target: ReturnType<Page["locator"]> | Point, options: { button?: "left" | "right"; ms?: number } = {}): Promise<void> {
    const point = "x" in target ? target : await this.centerOf(target);
    await this.moveTo(point, options.ms);
    await this.page.evaluate(([px, py]) => {
      (window as unknown as { __demoPointer?: { click: (a: number, b: number) => void } }).__demoPointer?.click(px, py);
    }, [point.x, point.y] as const);
    await this.page.mouse.click(point.x, point.y, { button: options.button ?? "left" });
  }

  /** Presses and drags to `to` (the app's pointer-based session drag). */
  async drag(from: ReturnType<Page["locator"]>, to: Point, ms = 900): Promise<void> {
    const start = await this.centerOf(from);
    await this.moveTo(start);
    await this.page.mouse.down();
    await this.moveTo({ x: start.x + 24, y: start.y + 4 }, 120);
    await this.moveTo(to, ms);
    await this.wait(350);
    await this.page.mouse.up();
  }

  async type(text: string, delay = 45): Promise<void> {
    await this.page.keyboard.type(text, { delay });
  }

  async press(keys: string, after = 600): Promise<void> {
    await this.page.keyboard.press(keys);
    await this.wait(after);
  }

  async hidePointer(): Promise<void> {
    await this.page.evaluate(() => {
      (window as unknown as { __demoPointer?: { hide: () => void } }).__demoPointer?.hide();
    });
  }

  /** Calls one of the demo backend's controls (`window.__demo`). */
  async demo(control: string, ...args: unknown[]): Promise<void> {
    await this.page.evaluate(
      ([name, values]) => {
        const controls = (window as unknown as { __demo: Record<string, (...a: unknown[]) => void> }).__demo;
        controls[name]?.(...values);
      },
      [control, args] as const,
    );
  }
}

interface Frame {
  data: Buffer;
  timestamp: number;
}

/**
 * Records what the page paints, frames with their times for ffmpeg. At 1× scale it uses the CDP
 * screencast (every paint); above 1× it takes screenshots in a loop instead, since the headless
 * screencast only delivers CSS-pixel frames.
 */
export class Recorder {
  private readonly page: Page;
  private frames: Frame[] = [];
  private session: CDPSession | null = null;
  private polling: Promise<void> | null = null;
  private recording = false;

  constructor(page: Page) {
    this.page = page;
  }

  /** `scale`: device pixels per CSS pixel of the frames (the page's own scale). */
  async start(scale = 1): Promise<void> {
    this.frames = [];
    const session = await this.page.context().newCDPSession(this.page);
    this.session = session;
    this.recording = true;
    if (scale > 1) {
      const viewport = this.page.viewportSize();
      if (!viewport) throw new Error("the page has no viewport");
      const clip = { x: 0, y: 0, width: viewport.width, height: viewport.height, scale };
      this.polling = (async () => {
        while (this.recording) {
          const shot = await session.send("Page.captureScreenshot", { format: "png", optimizeForSpeed: true, clip });
          this.frames.push({ data: Buffer.from(shot.data, "base64"), timestamp: Date.now() / 1000 });
        }
      })();
      return;
    }
    session.on("Page.screencastFrame", (frame: { data: string; sessionId: number; metadata: { timestamp?: number } }) => {
      this.frames.push({ data: Buffer.from(frame.data, "base64"), timestamp: frame.metadata.timestamp ?? Date.now() / 1000 });
      void session.send("Page.screencastFrameAck", { sessionId: frame.sessionId }).catch(() => undefined);
    });
    await session.send("Page.startScreencast", { format: "png", everyNthFrame: 1 });
  }

  /** Stops and writes the frames plus an ffmpeg concat list; resolves to the list's path. */
  async stop(dir: string, holdLast = 1.5): Promise<string> {
    this.recording = false;
    if (this.polling) {
      await this.polling;
      this.polling = null;
    } else if (this.session) {
      await this.session.send("Page.stopScreencast");
    }
    if (this.session) {
      await this.session.detach();
      this.session = null;
    }
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dir, { recursive: true });
    const lines: string[] = [];
    this.frames.forEach((frame, index) => {
      const name = `frame-${String(index).padStart(5, "0")}.png`;
      writeFileSync(path.join(dir, name), frame.data);
      const next = this.frames[index + 1];
      const duration = next ? Math.max(0.001, next.timestamp - frame.timestamp) : holdLast;
      lines.push(`file '${name}'`, `duration ${duration.toFixed(4)}`);
    });
    // The concat demuxer ignores the last duration unless the last file is listed again.
    const last = this.frames.length - 1;
    if (last >= 0) lines.push(`file 'frame-${String(last).padStart(5, "0")}.png'`);
    const list = path.join(dir, "frames.txt");
    writeFileSync(list, `${lines.join("\n")}\n`);
    return list;
  }
}
