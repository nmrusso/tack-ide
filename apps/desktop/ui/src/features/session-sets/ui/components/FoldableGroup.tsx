import { ChevronDown, ChevronRight } from "lucide-react";
import { useId, type ReactNode } from "react";

interface FoldableGroupProps {
  title: string;
  count: number;
  unfolded: boolean;
  onToggle: () => void;
  /** Name of the button that folds it, and of its list. */
  toggleLabel: string;
  listLabel: string;
  /** Its rows (`li`). */
  children: ReactNode;
}

/** A group under a project's sessions in the sidebar: a header that folds it and counts its rows. */
export function FoldableGroup({ title, count, unfolded, onToggle, toggleLabel, listLabel, children }: FoldableGroupProps) {
  const listId = useId();
  const Chevron = unfolded ? ChevronDown : ChevronRight;
  return (
    <div className="mt-1 flex flex-col gap-0.5">
      <button
        type="button"
        aria-expanded={unfolded}
        aria-controls={listId}
        aria-label={toggleLabel}
        onClick={onToggle}
        className="flex items-center gap-1 rounded-sm px-1 py-0.5 text-left text-xs font-medium text-muted-foreground hover:text-foreground"
      >
        <Chevron aria-hidden className="size-3.5 shrink-0" />
        <span title={title} className="min-w-0 flex-1 truncate">
          {title}
        </span>
        <span className="tabular-nums">{count}</span>
      </button>
      <ul id={listId} hidden={!unfolded} aria-label={listLabel} className="flex flex-col gap-0.5 pl-3">
        {children}
      </ul>
    </div>
  );
}
