import { createContext, useContext } from "react";
import type { DiffWindowReview } from "@/features/changes/domain/types";

/**
 * Inside the popped-out diff's window, whose work its reviews are about: the main window's active
 * session and its selected subagent, as the main window says (`null`: none). The window has no
 * sessions of its own.
 */
const DiffWindowReviewContext = createContext<DiffWindowReview | null | undefined>(undefined);

/** Gives the popped-out diff's content whose work its reviews are about. */
export const DiffWindowReviewProvider = DiffWindowReviewContext.Provider;

/**
 * Whose work a review in the popped-out diff is about (`null`: nobody's); `undefined` outside that
 * window (the main window's own active session counts there).
 */
export function useDiffWindowReview(): DiffWindowReview | null | undefined {
  return useContext(DiffWindowReviewContext);
}
