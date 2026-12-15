import { useCallback, useLayoutEffect, useRef, useState } from "react";

/** How close to the end (px) still counts as being at the bottom. */
const BOTTOM_SLACK_PX = 24;

/**
 * Keeps a scroller at its end while new content arrives (`content` changes), until the user scrolls
 * away from the end; `jumpToLatest` goes back there and follows again. `following` says which.
 * `stick` keeps the end in view after the content's height changed some other way (a virtualized
 * list measuring its rows); it reads where the user is synchronously, so a re-render inside the same
 * scroll event never pulls them back down.
 */
export function useStickToBottom<T extends HTMLElement>(content: unknown) {
  const ref = useRef<T>(null);
  const followingNow = useRef(true);
  const [following, setFollowing] = useState(true);

  const onScroll = useCallback(() => {
    const el = ref.current;
    if (!el) return;
    const atEnd = el.scrollHeight - el.scrollTop - el.clientHeight <= BOTTOM_SLACK_PX;
    followingNow.current = atEnd;
    setFollowing(atEnd);
  }, []);

  const stick = useCallback(() => {
    const el = ref.current;
    if (el && followingNow.current) el.scrollTop = el.scrollHeight;
  }, []);

  useLayoutEffect(() => {
    stick();
  }, [content, following, stick]);

  const jumpToLatest = useCallback(() => {
    const el = ref.current;
    if (el) el.scrollTop = el.scrollHeight;
    followingNow.current = true;
    setFollowing(true);
  }, []);

  return { ref, following, onScroll, jumpToLatest, stick };
}
