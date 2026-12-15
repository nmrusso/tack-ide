import { useEffect, useState, type RefObject } from "react";
import { useTranslation } from "react-i18next";
import { ResizeHandle } from "@/shared/ui/atoms/resize-handle";
import { annotationsHeightWithin, PREVIEW_LAYOUT } from "../../domain/previewLayout";

/** Keyboard step of the annotations splitter (pixels; `Shift`: four times). */
const SPLITTER_STEP = 16;

/** The height of `ref`'s element, followed as it changes (`0`: not measured yet). */
function useHeightOf(ref: RefObject<HTMLElement | null>): number {
  const [height, setHeight] = useState(0);
  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    const measure = () => {
      setHeight(element.getBoundingClientRect().height);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => {
      observer.disconnect();
    };
  }, [ref]);
  return height;
}

/**
 * The border between the page and the annotations below it: an ARIA window splitter (drag, `↑`/`↓`,
 * `Shift` for bigger steps, double-click for the default height) whose value is their height.
 */
export function AnnotationsSplitter({
  height,
  bodyRef,
  onHeight,
}: {
  height: number;
  bodyRef: RefObject<HTMLDivElement | null>;
  onHeight: (height: number) => void;
}) {
  const { t } = useTranslation();
  // The most they can take leaves the page its least height (unbounded until the body is measured).
  const most = annotationsHeightWithin(Number.POSITIVE_INFINITY, useHeightOf(bodyRef));
  const change = (next: number) => {
    onHeight(annotationsHeightWithin(next, bodyRef.current?.getBoundingClientRect().height ?? 0));
  };
  return (
    <ResizeHandle
      orientation="horizontal"
      label={t("runs.preview.annotationsSplitter")}
      value={height}
      min={PREVIEW_LAYOUT.minAnnotations}
      max={Math.max(most, PREVIEW_LAYOUT.minAnnotations)}
      step={SPLITTER_STEP}
      bigStep={4 * SPLITTER_STEP}
      // The annotations sit below the handle: they grow as it moves up.
      reverse
      onChange={change}
      onDragResize={({ position }) => {
        const box = bodyRef.current?.getBoundingClientRect();
        if (box) change(box.bottom - position);
      }}
      onReset={() => {
        change(PREVIEW_LAYOUT.defaultAnnotations);
      }}
      style={{ height: PREVIEW_LAYOUT.splitter }}
      className="shrink-0 border-t border-border bg-transparent hover:bg-primary/30 focus-visible:bg-primary/50"
    />
  );
}
