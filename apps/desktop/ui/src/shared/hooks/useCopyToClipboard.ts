import { useCallback, useEffect, useRef, useState } from "react";
import { writeClipboardText } from "@/shared/adapters/clipboard";

/** How long a button says "Copied" after a copy. */
const COPIED_FEEDBACK_MS = 2000;

export interface CopyToClipboard {
  /** A copy succeeded less than `resetMs` ago. */
  copied: boolean;
  /** Puts `text` on the clipboard; resolves to whether it could (a refusal is logged, never thrown). */
  copy: (text: string) => Promise<boolean>;
}

/** Copies text through the clipboard adapter and says "Copied" for `resetMs` (a new copy restarts it). */
export function useCopyToClipboard(resetMs: number = COPIED_FEEDBACK_MS): CopyToClipboard {
  const [copied, setCopied] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const mounted = useRef(false);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      if (timer.current !== null) clearTimeout(timer.current);
      timer.current = null;
    };
  }, []);

  const copy = useCallback(
    async (text: string) => {
      try {
        await writeClipboardText(text);
      } catch (error) {
        console.warn("cannot copy to the clipboard", error);
        return false;
      }
      if (!mounted.current) return true;
      if (timer.current !== null) clearTimeout(timer.current);
      setCopied(true);
      timer.current = setTimeout(() => {
        timer.current = null;
        setCopied(false);
      }, resetMs);
      return true;
    },
    [resetMs],
  );

  return { copied, copy };
}
