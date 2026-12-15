import { useCallback, useState } from "react";

/** How many rows of a long list to draw: `part` at first, and as many again on each `showMore`. */
export function useShownPart(part: number): { limit: number; showMore: () => void } {
  const [limit, setLimit] = useState(part);
  const showMore = useCallback(() => {
    setLimit((now) => now + part);
  }, [part]);
  return { limit, showMore };
}
