import { useCallback, useEffect, useState } from "react";
import { PAUSE_MS } from "@/features/inbox/domain/requests";

/**
 * The pause of something that just came up where the user may be pressing (the inbox's rule, for what
 * shows outside it): `settling` from its mount until it has been there for `PAUSE_MS`; a press meanwhile,
 * or something to press that comes up later (`restart`), starts it over.
 */
export function useSettling(): [settling: boolean, restart: () => void] {
  const [settling, setSettling] = useState(true);
  const [presses, setPresses] = useState(0);

  useEffect(() => {
    const timer = setTimeout(() => {
      setSettling(false);
    }, PAUSE_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [presses]);

  return [
    settling,
    useCallback(() => {
      setSettling(true);
      setPresses((count) => count + 1);
    }, []),
  ];
}
