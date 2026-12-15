/**
 * The demo's stand-in for the native preview webview. The real app lays a child webview over the
 * preview pane's slot (at the rect the UI sends) and injects a picker into the page; here an iframe
 * with the sample shop's page sits at the same rect, and the same kind of picker (hover outline, click
 * to mark) reports picks through the same `preview-picked` event the UI listens to.
 */
import { events } from "../../src/bindings";
import type { Handlers } from "../backend/ipc";

const PAGE_URL = "http://localhost:5173/products/stoneware-mug";
const PAGE_SRC = new URL("./acme-product.html", import.meta.url).href;
const SNAPSHOT_DIR = "/home/dev/.local/share/tack-ide/preview/snapshots";

interface Rect {
  x: number | null;
  y: number | null;
  width: number | null;
  height: number | null;
}

/** Hook the capture harness may install: a PNG data URL of a window region (CSS px). */
type RegionCapture = (rect: { x: number; y: number; width: number; height: number }) => Promise<string>;

interface Surface {
  id: string;
  frame: HTMLIFrameElement;
  visible: boolean;
  picking: boolean;
}

const surfaces = new Map<string, Surface>();
const snapshots = new Map<string, string>();
let suspended = false;
let count = 0;

function place(surface: Surface, rect: Rect): void {
  const style = surface.frame.style;
  style.left = `${rect.x ?? 0}px`;
  style.top = `${rect.y ?? 0}px`;
  style.width = `${rect.width ?? 0}px`;
  style.height = `${rect.height ?? 0}px`;
}

function show(surface: Surface): void {
  surface.frame.style.display = surface.visible && !suspended ? "block" : "none";
}

function cssPath(element: Element): string {
  const parts: string[] = [];
  let node: Element | null = element;
  while (node && node.tagName !== "BODY" && parts.length < 4) {
    const tag = node.tagName.toLowerCase();
    const classes = [...node.classList].slice(0, 2).map((c) => `.${c}`).join("");
    parts.unshift(node.id ? `#${node.id}` : `${tag}${classes}`);
    if (node.id) break;
    node = node.parentElement;
  }
  return parts.join(" > ");
}

/** A snapshot of the marked element: the harness's real pixels when it runs, else a placeholder. */
async function snapshotOf(surface: Surface, box: DOMRect, text: string): Promise<string> {
  const frame = surface.frame.getBoundingClientRect();
  const capture = (window as unknown as { __demoCaptureRegion?: RegionCapture }).__demoCaptureRegion;
  if (capture) {
    return capture({ x: frame.left + box.left, y: frame.top + box.top, width: box.width, height: box.height });
  }
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${Math.round(box.width)}" height="${Math.round(box.height)}"><rect width="100%" height="100%" fill="#1f2937"/><text x="12" y="24" fill="#e5e7eb" font-family="sans-serif" font-size="14">${text.slice(0, 40)}</text></svg>`;
  return `data:image/svg+xml;base64,${btoa(svg)}`;
}

function installPicker(surface: Surface): void {
  const doc = surface.frame.contentDocument;
  if (!doc || doc.getElementById("demo-pick-outline")) return;
  const outline = doc.createElement("div");
  outline.id = "demo-pick-outline";
  outline.style.cssText =
    "position:fixed;pointer-events:none;border:2px solid #3b82f6;background:rgba(59,130,246,.12);border-radius:3px;z-index:99999;display:none;transition:all 60ms ease-out";
  const label = doc.createElement("div");
  label.style.cssText =
    "position:absolute;left:-2px;top:-24px;background:#3b82f6;color:#fff;font:600 11px/18px ui-monospace,monospace;padding:0 6px;border-radius:3px;white-space:nowrap";
  outline.appendChild(label);
  doc.body.appendChild(outline);

  doc.addEventListener("mousemove", (event) => {
    if (!surface.picking) return;
    const target = event.target as Element | null;
    if (!target || target === doc.body || target === outline) return;
    const box = target.getBoundingClientRect();
    Object.assign(outline.style, {
      display: "block",
      left: `${box.left - 2}px`,
      top: `${box.top - 2}px`,
      width: `${box.width + 4}px`,
      height: `${box.height + 4}px`,
    });
    label.textContent = `${cssPath(target).split(" > ").pop() ?? ""}  ${Math.round(box.width)}×${Math.round(box.height)}`;
  });

  doc.addEventListener(
    "click",
    (event) => {
      if (!surface.picking) return;
      event.preventDefault();
      event.stopPropagation();
      const target = event.target as HTMLElement | null;
      if (!target) return;
      surface.picking = false;
      outline.style.display = "none";
      const box = target.getBoundingClientRect();
      const text = (target.innerText || target.textContent || "").trim().slice(0, 80);
      count += 1;
      const path = `${SNAPSHOT_DIR}/pick-${count}.png`;
      void snapshotOf(surface, box, text).then((url) => {
        snapshots.set(path, url);
        void events.previewPicked.emit({
          previewId: surface.id,
          snapshotPath: path,
          pick: {
            kind: "element",
            url: PAGE_URL,
            element: {
              selector: cssPath(target),
              tag: target.tagName.toLowerCase(),
              elementId: target.id || null,
              classes: [...target.classList],
              rect: { x: box.left, y: box.top, width: box.width, height: box.height },
              width: Math.round(box.width),
              height: Math.round(box.height),
              text,
              source: target.closest("[data-source]")?.getAttribute("data-source") ?? null,
            },
          },
        });
      });
    },
    true,
  );
}

function navigated(surface: Surface): void {
  void events.previewNavigated.emit({
    previewId: surface.id,
    url: PAGE_URL,
    title: surface.frame.contentDocument?.title ?? null,
    canGoBack: false,
    canGoForward: false,
  });
}

/** The annotations message, in the shape the real backend composes it (`runs` annotation_composer). */
function annotationMessage(
  annotations: readonly { imagePath?: string | null; url?: string | null; selector?: string | null; width?: number | null; height?: number | null; source?: string | null; note?: string | null }[],
  note: string | null,
  worktree: string | null,
): string {
  const n = annotations.length;
  let message = `UI feedback on the running app (${n} annotation${n === 1 ? "" : "s"} from the preview; screenshots are the image files below).\n`;
  if (worktree) message += `Worktree: ${worktree}\n`;
  if (note?.trim()) message += `\n${note.trim()}\n`;
  annotations.forEach((a, index) => {
    message += `\nAnnotation ${index + 1}:\n`;
    if (a.imagePath) message += `${a.imagePath}\n`;
    if (a.url) message += `Page: ${a.url}\n`;
    if (a.selector) message += a.width && a.height ? `Element: \`${a.selector}\` (${a.width}×${a.height} px)\n` : `Element: \`${a.selector}\`\n`;
    if (a.source) message += `Source: ${a.source}\n`;
    if (a.note?.trim()) message += `Note: ${a.note.trim()}\n`;
  });
  return message.trimEnd();
}

export const previewSurface = {
  handlers(typeInto: (sessionId: string, text: string) => void) {
    return {
      openPreview: (command) => {
        count += 1;
        const frame = document.createElement("iframe");
        frame.title = "preview";
        frame.src = PAGE_SRC;
        frame.style.cssText = "position:fixed;border:0;z-index:5;background:#fff";
        const surface: Surface = { id: `pv-${count}`, frame, visible: command.visible, picking: false };
        surfaces.set(surface.id, surface);
        place(surface, command.bounds);
        show(surface);
        frame.addEventListener("load", () => {
          installPicker(surface);
          navigated(surface);
        });
        document.body.appendChild(frame);
        return { id: surface.id, worktree: command.worktree ?? null, runId: command.runId ?? null, url: PAGE_URL, bounds: command.bounds, visible: command.visible, picking: null };
      },
      closePreview: (command) => {
        surfaces.get(command.previewId)?.frame.remove();
        surfaces.delete(command.previewId);
        return null;
      },
      setPreviewBounds: (command) => {
        const surface = surfaces.get(command.previewId);
        if (surface) place(surface, command.bounds);
        return null;
      },
      setPreviewVisible: (command) => {
        const surface = surfaces.get(command.previewId);
        if (surface) {
          surface.visible = command.visible;
          show(surface);
        }
        return null;
      },
      suspendPreviews: (command) => {
        suspended = command.suspended;
        for (const surface of surfaces.values()) show(surface);
        return null;
      },
      navigatePreview: (command) => {
        const surface = surfaces.get(command.previewId);
        if (surface && command.navigation.kind === "reload") surface.frame.contentWindow?.location.reload();
        return null;
      },
      startPreviewPicking: (command) => {
        const surface = surfaces.get(command.previewId);
        if (surface) surface.picking = true;
        return null;
      },
      stopPreviewPicking: (command) => {
        const surface = surfaces.get(command.previewId);
        if (surface) surface.picking = false;
        return null;
      },
      capturePreview: async (command) => {
        const surface = surfaces.get(command.previewId);
        count += 1;
        const path = `${SNAPSHOT_DIR}/view-${count}.png`;
        if (surface) {
          const box = surface.frame.getBoundingClientRect();
          snapshots.set(path, await snapshotOf(surface, new DOMRect(0, 0, box.width, box.height), "page"));
        }
        return { path };
      },
      readPreviewSnapshot: (query) => snapshots.get(query.path) ?? "",
      sendPreviewAnnotations: (command) => {
        const message = annotationMessage(command.annotations, command.note ?? null, command.worktree ?? null);
        typeInto(command.sessionId, message);
        return { delivery: "delivered", message };
      },
    } satisfies Handlers;
  },
};
