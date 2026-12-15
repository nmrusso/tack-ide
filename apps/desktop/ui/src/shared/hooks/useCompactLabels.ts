import { useLayoutEffect, useRef, useState, type RefObject } from "react";

/**
 * How tab strips with little room show their tabs: always with their names (`off`), always as icons
 * (`on`, the name as tooltip and accessible label), or as icons only when the names do not fit (`auto`).
 */
export type CompactTabs = "off" | "on" | "auto";

/** Room a strip keeps besides its labels (gaps, paddings) before it turns compact, in CSS pixels. */
const SLACK = 2;

/**
 * Whether a strip of tabs (or toggles) shows short forms (icons, short names) instead of its full
 * labels: always (`on`), never (`off`), or (`auto`) when the full labels, laid out at their natural
 * width in `measureRef` (an invisible copy, `aria-hidden`), are wider than `containerRef`. Both are
 * watched, so a narrower panel or a longer translation switches it.
 */
export function useCompactLabels(
  setting: CompactTabs,
): { compact: boolean; containerRef: RefObject<HTMLDivElement | null>; measureRef: RefObject<HTMLDivElement | null> } {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const measureRef = useRef<HTMLDivElement | null>(null);
  const [tooNarrow, setTooNarrow] = useState(false);

  useLayoutEffect(() => {
    if (setting !== "auto") return;
    const container = containerRef.current;
    const measure = measureRef.current;
    if (!container || !measure) return;
    const check = () => {
      const available = container.clientWidth;
      // Not laid out (hidden panel): keep what it was.
      if (available <= 0) return;
      setTooNarrow(measure.scrollWidth + SLACK > available);
    };
    check();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(check);
    observer.observe(container);
    observer.observe(measure);
    return () => {
      observer.disconnect();
    };
  }, [setting]);

  const compact = setting === "on" || (setting === "auto" && tooNarrow);
  return { compact, containerRef, measureRef };
}
