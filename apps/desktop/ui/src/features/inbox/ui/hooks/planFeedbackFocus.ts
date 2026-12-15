import { useEffect, type RefObject } from "react";
import type { RequestKey } from "@/features/inbox/domain/requests";

/** How each shown plan puts the keyboard in its feedback, by request. */
const focusers = new Map<RequestKey, () => void>();

/** A shown plan answers `focusPlanFeedback(key)` by focusing `field` (its feedback). */
export function usePlanFeedbackFocus(key: RequestKey, field: RefObject<HTMLTextAreaElement | null>): void {
  useEffect(() => {
    const focus = () => {
      field.current?.focus();
    };
    focusers.set(key, focus);
    return () => {
      if (focusers.get(key) === focus) focusers.delete(key);
    };
  }, [key, field]);
}

/** Asks the plan of request `key` to put the keyboard in its feedback (nothing when it is not shown). */
export function focusPlanFeedback(key: RequestKey): void {
  focusers.get(key)?.();
}
