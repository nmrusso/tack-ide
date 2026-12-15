import type { ReactNode } from "react";
import { cn } from "@/shared/lib/utils";

interface RowDetailsProps {
  /** The worktree it works in: takes what room is left, down to its icon. */
  place: ReactNode;
  children: ReactNode;
  className?: string;
}

/**
 * The details at the end of a sidebar row (a session's or a subagent's), in a row that wraps
 * (`ROW_WRAPS`): beside the name while the name keeps its readable part, else on a line of their own below
 * it. They are whole either way, but for the worktree's label; with none they take no room.
 */
export function RowDetails({ place, children, className }: RowDetailsProps) {
  return (
    <span
      data-row-details=""
      className={cn(
        "ml-auto flex max-w-full min-w-0 items-center justify-end gap-1 has-[>[data-row-place]:not(:empty)]:grow",
        // Every detail can be absent: without any, no gap either.
        "[&:not(:has(>:not(:empty)))]:hidden",
        className,
      )}
    >
      <span data-row-place="" className="flex w-3 max-w-16 min-w-0 grow justify-end empty:hidden">
        {place}
      </span>
      {children}
    </span>
  );
}
