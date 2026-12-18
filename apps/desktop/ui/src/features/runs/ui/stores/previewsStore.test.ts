import { describe, expect, it } from "vitest";
import { usePreviewsStore } from "./previewsStore";
import { annotationInput, annotationOfPick } from "../../domain/previews";

const element = {
  previewId: "pv-1",
  snapshotPath: "/data/preview/snapshots/a.png",
  pick: {
    kind: "element" as const,
    url: "http://localhost:5173/cart",
    element: {
      selector: "main > button.buy",
      tag: "button",
      elementId: null,
      classes: ["buy"],
      rect: { x: 10, y: 20, width: 120.4, height: 32 },
      width: 120,
      height: 32,
      text: "Buy now",
      source: "src/Cart.tsx:42",
    },
  },
};

/** The annotation of the element mark above. */
function annotation1() {
  const annotation = annotationOfPick(element, "a1");
  if (!annotation) throw new Error("no annotation");
  return annotation;
}

describe("annotations from picks", () => {
  it("an element mark keeps its selector, size, source and text", () => {
    expect(annotationOfPick(element, "a1")).toEqual({
      id: "a1",
      kind: "element",
      snapshotPath: "/data/preview/snapshots/a.png",
      thumbnail: null,
      url: "http://localhost:5173/cart",
      selector: "main > button.buy",
      width: 120,
      height: 32,
      source: "src/Cart.tsx:42",
      text: "Buy now",
      note: "",
    });
  });

  it("a region keeps its rounded size; a cancel is no annotation", () => {
    const region = annotationOfPick(
      { previewId: "pv-1", snapshotPath: "/s/r.png", pick: { kind: "region", url: "http://localhost:5173/", rect: { x: 0, y: 0, width: 300.6, height: 99.2 } } },
      "a2",
    );
    expect(region).toMatchObject({ kind: "region", selector: null, width: 301, height: 99 });
    expect(annotationOfPick({ previewId: "pv-1", snapshotPath: null, pick: { kind: "cancelled" } }, "a3")).toBeNull();
  });

  it("sends the snapshot path, the page, what was marked and the note (blank notes left out)", () => {
    const annotation = annotation1();
    expect(annotationInput({ ...annotation, note: "  Make it green " })).toEqual({
      imagePath: "/data/preview/snapshots/a.png",
      url: "http://localhost:5173/cart",
      selector: "main > button.buy",
      width: 120,
      height: 32,
      source: "src/Cart.tsx:42",
      note: "Make it green",
    });
    expect(annotationInput({ ...annotation, note: "   " }).note).toBeNull();
  });
});

describe("previews store", () => {
  it("follows a preview's page and its picking; forgets it when closed", () => {
    const store = usePreviewsStore.getState();
    store.opened({ id: "pv-1", worktree: "/w", runId: "r1", url: "http://localhost:5173/", bounds: { x: 0, y: 0, width: 1, height: 1 }, visible: true, picking: null, canCapture: true });
    store.navigated({ previewId: "pv-1", url: "http://localhost:5173/cart", title: "Cart", canGoBack: true, canGoForward: false });
    store.setPicking("pv-1", "element");
    expect(usePreviewsStore.getState().previews["pv-1"]).toMatchObject({
      runId: "r1",
      url: "http://localhost:5173/cart",
      title: "Cart",
      canGoBack: true,
      picking: "element",
    });
    store.closed("pv-1");
    expect(usePreviewsStore.getState().previews).toEqual({});
  });

  it("keeps each run's annotations: add, note, remove, clear", () => {
    const store = usePreviewsStore.getState();
    const annotation = annotation1();
    store.addAnnotation("r1", annotation);
    store.addAnnotation("r1", { ...annotation, id: "a2" });
    store.setNote("r1", "a1", "bigger");
    store.setThumbnail("r1", "a1", "data:image/png;base64,AAAA");
    store.removeAnnotation("r1", "a2");
    expect(usePreviewsStore.getState().annotations.r1).toEqual([
      { ...annotation, note: "bigger", thumbnail: "data:image/png;base64,AAAA" },
    ]);
    store.clearAnnotations("r1");
    expect(usePreviewsStore.getState().annotations.r1).toBeUndefined();
  });
});
