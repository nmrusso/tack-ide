import { getCurrentWebview } from "@tauri-apps/api/webview";

/**
 * Whether the engine counts the zoom in `devicePixelRatio`, once seen: kept for the webview's life, since
 * a reloaded page may find the zoom already there, with no change to tell it from.
 */
const COUNTS_ZOOM_KEY = "tack-ide.engineCountsZoom";

/** The zoom this page has (a webview starts with none; a reloaded page is told by its first `setWebviewZoom`). */
let zoom = 1;
/** This page has not zoomed yet. */
let fresh = true;
/** Stops waiting for the last zoom to show. */
let stopWaiting: () => void = () => undefined;
/** The engine's own pixel ratio, once `devicePixelRatio` had to be corrected. */
let engineRatio: (() => number) | null = null;

/** What an earlier page of this webview saw of its engine; `null`: nothing yet. */
function engineSeen(): boolean | null {
  try {
    const seen = sessionStorage.getItem(COUNTS_ZOOM_KEY);
    return seen === null ? null : seen === "true";
  } catch {
    return null;
  }
}

function rememberEngine(countsZoom: boolean): void {
  try {
    sessionStorage.setItem(COUNTS_ZOOM_KEY, String(countsZoom));
  } catch {
    // No storage: a reloaded page finds out again.
  }
}

/** Makes `devicePixelRatio` count the zoom, for an engine that leaves it out. */
function correctPixelRatio(): void {
  const own = Object.getOwnPropertyDescriptor(window, "devicePixelRatio");
  if (!own) return;
  const engine = (): number => (own.get ? (own.get.call(window) as number) : (own.value as number));
  engineRatio = engine;
  Object.defineProperty(window, "devicePixelRatio", { configurable: true, get: () => engine() * zoom });
}

/**
 * A page zoom is meant to show in `devicePixelRatio`, which is what canvases are drawn by (a terminal's
 * WebGL text among them). Current WebKit and WebView2 do so; older WebKits (a Mac's comes with its
 * system) do not, and their canvases would be stretched. Told apart when the zoom shows: the page is
 * resized, before anything on it reads the ratio again.
 */
function watchPixelRatio(next: number): void {
  stopWaiting();
  const [ratio, width, before] = [window.devicePixelRatio, window.innerWidth, zoom];
  const onResize = () => {
    // The window itself was resized meanwhile: the zoom has not shown yet.
    if (Math.abs(window.innerWidth * next - width * before) > 2 * Math.max(next, before)) return;
    stopWaiting();
    zoom = next;
    if (engineRatio !== null) return;
    const countsZoom = window.devicePixelRatio !== ratio;
    rememberEngine(countsZoom);
    if (!countsZoom) correctPixelRatio();
  };
  window.addEventListener("resize", onResize, { capture: true });
  stopWaiting = () => {
    window.removeEventListener("resize", onResize, { capture: true });
  };
}

/** Zooms this window's page: everything it shows, its previews (webviews of their own) aside. */
export async function setWebviewZoom(factor: number): Promise<void> {
  const countsZoom = fresh ? engineSeen() : null;
  fresh = false;
  if (countsZoom !== null) {
    // Reloaded: whether the webview kept its zoom or not, this is the one it has from here on, and
    // nothing has been drawn yet.
    zoom = factor;
    if (!countsZoom) correctPixelRatio();
  } else if (factor !== zoom) watchPixelRatio(factor);
  await getCurrentWebview().setZoom(factor);
}
