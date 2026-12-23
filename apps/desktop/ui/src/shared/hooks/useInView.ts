import { useEffect, useState } from "react";

/**
 * Whether an element is in view: not scrolled away, nor in a hidden panel. Give `setElement` as its
 * `ref`. Where the platform cannot tell (no `IntersectionObserver`), every element is.
 */
export function useInView(): { inView: boolean; setElement: (element: Element | null) => void } {
  const [element, setElement] = useState<Element | null>(null);
  const [isSeen, setIsSeen] = useState(false);
  const canTell = typeof IntersectionObserver !== "undefined";

  useEffect(() => {
    if (!canTell || element === null) return;
    const observer = new IntersectionObserver((entries) => {
      const last = entries.at(-1);
      if (last) setIsSeen(last.isIntersecting);
    });
    observer.observe(element);
    return () => {
      observer.disconnect();
    };
  }, [canTell, element]);

  return { inView: canTell ? isSeen : element !== null, setElement };
}
