import { useEffect, useRef, useState } from "react";

/** Whether nothing of `text`'s content is cut or scrolled away, nor `text` by the pane `bar` lies over. */
function isWhole(text: HTMLElement | null, bar: HTMLElement | null): boolean {
  const pane = bar?.parentElement;
  if (!text || !pane) return false;
  const [own, around] = [text.getBoundingClientRect(), pane.getBoundingClientRect()];
  return (
    text.clientHeight > 0 &&
    text.scrollHeight <= text.clientHeight &&
    text.scrollWidth <= text.clientWidth &&
    // A fraction of a pixel of rounding cuts nothing.
    own.bottom <= around.bottom + 0.5 &&
    own.right <= around.right + 0.5
  );
}

/**
 * Whether the whole content (one child) of the element with `textRef` is in sight in the pane the one
 * with `barRef` lies over, as laid out: `inSight` is `null` until it was measured. The observer measures
 * before the first paint and whenever the pane, the text or its content changes size (another font size
 * too). `isInSight` measures now: what is on screen can be older than the last resize.
 */
export function useWholeInSight() {
  const barRef = useRef<HTMLElement>(null);
  const textRef = useRef<HTMLDivElement>(null);
  const [inSight, setInSight] = useState<boolean | null>(null);

  useEffect(() => {
    const [bar, text] = [barRef.current, textRef.current];
    const watched = [bar?.parentElement, text, text?.firstElementChild].filter((element) => element instanceof Element);
    const observer = new ResizeObserver(() => {
      setInSight(isWhole(text, bar));
    });
    for (const element of watched) observer.observe(element);
    return () => {
      observer.disconnect();
    };
  }, []);

  return { barRef, textRef, inSight, isInSight: () => isWhole(textRef.current, barRef.current) };
}
