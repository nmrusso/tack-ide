import { act, fireEvent, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useOverlaysStore } from "@/shared/state/overlays";
import { useToastsStore } from "@/shared/state/toasts";
import { pngOf } from "@/shared/testing/pictures";
import * as api from "../../adapters/documentsApi";
import { resetDocumentsApiFake } from "../../adapters/documentsApi.fake";
import { shrinkImage } from "../../adapters/thumbnail";
import { PrintedImagePreview } from "./PrintedImagePreview";

/** The preview over a stand-in for the terminal, which says what `xtermLinks.test.ts` sees the real one say. */

vi.mock("@/features/documents/adapters/documentsApi", async (importOriginal) =>
  (await import("@/features/documents/adapters/documentsApi.fake")).mockDocumentsApi(importOriginal),
);
vi.mock("@/features/documents/adapters/thumbnail", async () => (await import("@/features/documents/adapters/thumbnail.fake")).mockThumbnail());

/** A worktree of the project. */
const ROOT = "/app/.worktrees/x";

function Pane({ visible = true }: { visible?: boolean }) {
  const pane = useRef<HTMLDivElement>(null);
  return (
    <>
      <div ref={pane}>
        <textarea data-testid="terminal" />
      </div>
      <button type="button" data-testid="outside" />
      <PrintedImagePreview sessionId="a" root={ROOT} pane={pane} visible={visible} />
    </>
  );
}

const byId = (id: string) => document.querySelector<HTMLElement>(`[data-testid=${id}]`) ?? document.body;
const terminal = () => byId("terminal");
const preview = () => document.querySelector<HTMLImageElement>("[data-printed-image]");
const pass = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const reads = () => vi.mocked(api.previewPrintedImage).mock.calls.map(([, path]) => path);

const move = (x: number, y = 100) => fireEvent.mouseMove(terminal(), { clientX: x, clientY: y });
const say = (name: string, detail?: unknown) => fireEvent(terminal(), new CustomEvent(name, { bubbles: true, detail }));
const hover = (uri: string) => say("terminal-file-hover", { uri });
const leave = () => say("terminal-file-leave");
/** As xterm draws the row under the mouse again. */
const redraw = (uri: string) => { leave(); hover(uri); };

function comeTo(uri: string, x = 100, y = 100) {
  move(x, y);
  hover(uri);
}
async function show(uri: string) {
  comeTo(uri);
  await pass(300);
  expect(preview()?.src).toContain(pngOf(800, 600, uri));
}

/** Reads that answer when the test says so. */
function holdReads() {
  const answers: ((image: string | null) => void)[] = [];
  vi.mocked(api.previewPrintedImage).mockImplementation(() => new Promise((resolve) => answers.push(resolve)));
  return (index: number, image: string | null) => act(async () => {
    answers[index]?.(image);
    await vi.advanceTimersByTimeAsync(0);
  });
}

beforeEach(() => {
  resetDocumentsApiFake();
  vi.mocked(api.previewPrintedImage).mockImplementation((_id, path) => Promise.resolve(pngOf(800, 600, path)));
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe("the mouse on an image's path (P1)", () => {
  it("shows it after resting 300 ms, asked as it was printed, beside where the mouse is", async () => {
    render(<Pane />);
    comeTo("~/shots/a.png:3");
    await pass(200);
    move(140, 104);
    await pass(299);
    expect(api.previewPrintedImage).not.toHaveBeenCalled();

    await pass(1);

    expect(vi.mocked(api.previewPrintedImage).mock.calls).toEqual([["a", "~/shots/a.png:3"]]);
    expect(shrinkImage).toHaveBeenLastCalledWith(expect.any(String), { width: 960, height: 640 });
    expect(preview()?.style).toMatchObject({ left: "140px", top: "120px", width: "426px", height: "320px" });
    expect(preview()?.parentElement).toBe(document.body);
  });

  it("stays inside the window at its edges", async () => {
    render(<Pane />);
    comeTo("/tmp/a.png", window.innerWidth - 5, window.innerHeight - 5);
    await pass(300);

    const place = preview()?.style;
    expect(parseInt(place?.left ?? "") + parseInt(place?.width ?? "")).toBeLessThanOrEqual(window.innerWidth);
    expect(parseInt(place?.top ?? "") + parseInt(place?.height ?? "")).toBeLessThan(window.innerHeight - 5);
  });

  it("follows neither the mouse along the path nor reads again", async () => {
    render(<Pane />);
    await show("/tmp/a.png");
    move(160);
    await pass(1000);

    expect(preview()?.style.left).toBe("100px");
    expect(reads()).toEqual(["/tmp/a.png"]);
  });
});

describe("the file it shows is the one a click opens (P2)", () => {
  it.each([
    ["shots/a.png", `${ROOT}/shots/a.png`],
    ["./shots/a.png:12:3", `${ROOT}/shots/a.png`],
    [`file://${ROOT}/a%20b.png#x`, `${ROOT}/a b.png`],
    ["../a.png", "../a.png"],
    ["/app/shots/a.png:3", "/app/shots/a.png:3"],
    ["~/a.png", "~/a.png"],
    ["file:///tmp/a.png", "file:///tmp/a.png"],
  ])("%s is asked for as %s", async (printed, asked) => {
    render(<Pane />);
    comeTo(printed);
    await pass(300);

    expect(vi.mocked(api.previewPrintedImage).mock.calls).toEqual([["a", asked]]);
  });

  it("asks for nothing where a click finds nothing, though the backend would read the path otherwise", async () => {
    render(<Pane />);
    comeTo("shots/a.png:12-20");
    await pass(1000);

    expect(api.previewPrintedImage).not.toHaveBeenCalled();
  });
});

it("says while it shows that it covers what it crosses, so a native preview under it hides", async () => {
  const { rerender } = render(<Pane />);
  expect(useOverlaysStore.getState().open).toEqual({});
  await show("/tmp/a.png");
  expect(useOverlaysStore.getState().open).toEqual({ "printed-image:a": preview() });

  fireEvent.keyDown(terminal(), { key: "x" });
  expect(useOverlaysStore.getState().open).toEqual({});

  move(120);
  await pass(300);
  expect(useOverlaysStore.getState().open).toEqual({ "printed-image:a": preview() });
  rerender(<Pane visible={false} />);
  expect(useOverlaysStore.getState().open).toEqual({});
});

describe("what takes it away (P3)", () => {
  const WAYS: [string, () => unknown][] = [
    ["a key", () => fireEvent.keyDown(terminal(), { key: "x" })],
    ["the wheel", () => fireEvent.wheel(terminal())],
    ["a button", () => fireEvent.mouseDown(terminal())],
    ["the window losing the focus", () => fireEvent.blur(window)],
    ["the window changing its size", () => fireEvent(window, new Event("resize"))],
    ["the mouse out of the pane, though the terminal says nothing", () => fireEvent.mouseMove(byId("outside"), { clientX: 5, clientY: 5 })],
  ];

  it.each(WAYS)("%s: at once, also before it is asked for or read", async (_way, go) => {
    render(<Pane />);
    await show("/tmp/a.png");
    go();
    expect(preview()).toBeNull();
    leave();
    await pass(1000);

    comeTo("/tmp/b.png", 200);
    await pass(200);
    go();
    await pass(1000);
    expect(reads()).toEqual(["/tmp/a.png"]);
    leave();
    await pass(1000);

    const answer = holdReads();
    comeTo("/tmp/c.png", 300);
    await pass(300);
    expect(reads()).toEqual(["/tmp/a.png", "/tmp/c.png"]);
    go();
    await answer(0, pngOf());
    expect(preview()).toBeNull();
  });

  it("leaving the path: nothing is read before 300 ms, nor shown after", async () => {
    render(<Pane />);
    await show("/tmp/a.png");
    leave();
    await pass(50);
    expect(preview()).toBeNull();

    comeTo("/tmp/b.png", 200);
    await pass(290);
    leave();
    await pass(1000);
    expect(reads()).toEqual(["/tmp/a.png"]);

    const answer = holdReads();
    comeTo("/tmp/c.png", 300);
    await pass(300);
    leave();
    await answer(0, pngOf());
    expect(preview()).toBeNull();
  });

  it("the terminal hidden or gone; shown again, a hover from where the mouse was says nothing", async () => {
    const { rerender, unmount } = render(<Pane />);
    await show("/tmp/a.png");
    rerender(<Pane visible={false} />);
    expect(preview()).toBeNull();

    rerender(<Pane />);
    hover("/tmp/a.png");
    await pass(1000);
    expect(reads()).toEqual(["/tmp/a.png"]);

    move(110);
    await pass(300);
    expect(preview()).not.toBeNull();
    unmount();
    expect(preview()).toBeNull();
  });

  it("a key while its small copy is drawn: it does not show", async () => {
    let drawn: (copy: string) => void = () => undefined;
    vi.mocked(shrinkImage).mockImplementationOnce(() => new Promise((resolve) => { drawn = resolve; }));
    render(<Pane />);
    comeTo("/tmp/a.png");
    await pass(300);
    expect(shrinkImage).toHaveBeenCalled();

    fireEvent.keyDown(terminal(), { key: "x" });
    drawn(pngOf());
    await pass(0);

    expect(preview()).toBeNull();
  });

  it("stays away on a redraw with the mouse still, and comes back when the mouse moves on the path", async () => {
    render(<Pane />);
    await show("/tmp/a.png");
    fireEvent.keyDown(terminal(), { key: "x" });

    redraw("/tmp/a.png");
    move(100); // the webview's own, with the mouse where it was
    await pass(1000);
    expect(preview()).toBeNull();

    move(101);
    await pass(300);
    expect(preview()).not.toBeNull();
  });

  it("does not come while text is selected", async () => {
    render(<Pane />);
    fireEvent.mouseMove(terminal(), { clientX: 100, clientY: 100, buttons: 1 });
    hover("/tmp/a.png");
    await pass(1000);

    expect(reads()).toEqual([]);
  });

  it("another path: one read at a time, for the last one only", async () => {
    render(<Pane />);
    const answer = holdReads();
    for (const [index, uri] of ["/tmp/a.png", "/tmp/b.png", "/tmp/c.png"].entries()) {
      leave();
      comeTo(uri, 100 + index);
      await pass(300);
    }
    expect(reads()).toEqual(["/tmp/a.png"]);

    await answer(0, pngOf(800, 600, "/tmp/a.png"));
    expect(preview()).toBeNull();
    expect(reads()).toEqual(["/tmp/a.png", "/tmp/c.png"]);

    await answer(1, pngOf(800, 600, "/tmp/c.png"));
    expect(preview()?.src).toContain(pngOf(800, 600, "/tmp/c.png"));
  });
});

it("a read that never ends holds the next ones for 10 s, not for ever", async () => {
  render(<Pane />);
  vi.mocked(api.previewPrintedImage).mockReturnValueOnce(new Promise(() => undefined));
  comeTo("/mnt/dead/a.png");
  await pass(300);
  leave();
  comeTo("/tmp/b.png", 120);
  await pass(9_900);
  expect(reads()).toEqual(["/mnt/dead/a.png"]);

  await pass(200);
  expect(reads()).toEqual(["/mnt/dead/a.png", "/tmp/b.png"]);
  expect(preview()?.src).toContain(pngOf(800, 600, "/tmp/b.png"));
});

describe("a redraw of the rows under the mouse (P4)", () => {
  it("leaves the image as it is, read once", async () => {
    render(<Pane />);
    await show("/tmp/a.png");
    const image = preview();

    for (let i = 0; i < 20; i += 1) {
      redraw("/tmp/a.png");
      expect(preview()).toBe(image);
      await pass(30);
    }

    expect(preview()).toBe(image);
    expect(reads()).toEqual(["/tmp/a.png"]);
  });

  it("does not start the wait again", async () => {
    render(<Pane />);
    comeTo("/tmp/a.png");
    for (let i = 0; i < 10; i += 1) {
      await pass(30);
      redraw("/tmp/a.png");
    }

    expect(preview()).not.toBeNull();
  });

  it("with another path there now shows that one", async () => {
    render(<Pane />);
    await show("/tmp/a.png");
    redraw("/tmp/b.png");
    expect(preview()).toBeNull();
    await pass(300);

    expect(preview()?.src).toContain(pngOf(800, 600, "/tmp/b.png"));
  });
});

it("takes neither the mouse nor the focus, and lets the keys, the button and the wheel through (P5)", async () => {
  render(<Pane />);
  terminal().focus();
  for (const press of [() => fireEvent.keyDown(terminal(), { key: "x" }), () => fireEvent.mouseDown(terminal()), () => fireEvent.wheel(terminal())]) {
    leave();
    await pass(50);
    move(90);
    await show("/tmp/a.png");
    expect(preview()).toHaveClass("pointer-events-none");
    expect(preview()).toHaveAttribute("aria-hidden", "true");
    expect(document.activeElement).toBe(terminal());

    const heard = vi.fn();
    for (const name of ["keydown", "mousedown", "wheel"]) terminal().addEventListener(name, heard, { once: true });
    expect(press()).toBe(true); // not prevented
    expect(heard).toHaveBeenCalledOnce();
  }
});

describe("a path with nothing to show (P6)", () => {
  it("is not asked for when it is no image by its extension", async () => {
    render(<Pane />);
    for (const [index, uri] of ["src/a.rs", "/tmp/a.pdf", "a.png.sh"].entries()) {
      leave();
      comeTo(uri, 100 + index);
      await pass(1000);
    }

    expect(api.previewPrintedImage).not.toHaveBeenCalled();
  });

  it.each([
    ["there is no picture", () => vi.mocked(api.previewPrintedImage).mockResolvedValue(null)],
    ["it cannot be read", () => vi.mocked(api.previewPrintedImage).mockRejectedValue({ kind: "unreadable", message: "no" })],
    ["it is over 50 megapixels", () => vi.mocked(shrinkImage).mockResolvedValueOnce(null)],
    ["it cannot be drawn", () => vi.mocked(shrinkImage).mockRejectedValueOnce(new Error("broken"))],
  ])("shows and says nothing when %s, asked once, and the next one shows", async (_why, arrange) => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    arrange();
    render(<Pane />);
    comeTo("/tmp/a.png");
    await pass(300);
    move(110);
    await pass(1000);

    expect(preview()).toBeNull();
    expect(useToastsStore.getState().toasts).toEqual([]);
    expect(reads()).toEqual(["/tmp/a.png"]);

    vi.mocked(api.previewPrintedImage).mockResolvedValue(pngOf(800, 600, "/tmp/b.png"));
    leave();
    move(120);
    await show("/tmp/b.png");
  });
});
