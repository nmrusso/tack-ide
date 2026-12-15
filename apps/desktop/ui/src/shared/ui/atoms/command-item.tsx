import { Command } from "cmdk";
import type { ReactNode } from "react";

const ITEM =
  "flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm data-[selected=true]:bg-accent data-[selected=true]:text-accent-foreground";
const GROUP =
  "px-1 py-1 [&_[cmdk-group-heading]]:px-2 [&_[cmdk-group-heading]]:py-1 [&_[cmdk-group-heading]]:text-xs [&_[cmdk-group-heading]]:font-semibold [&_[cmdk-group-heading]]:text-muted-foreground";

export interface CommandItemProps {
  /** What cmdk filters and selects by (unique in its list). */
  value: string;
  keywords: string[];
  icon: ReactNode;
  children: ReactNode;
  /** Something at its end: keys, a badge. */
  end?: ReactNode;
  onRun: () => void;
}

/** One entry of a command list (cmdk): an icon, what it is, and something at its end. */
export function CommandItem({ value, keywords, icon, children, end, onRun }: CommandItemProps) {
  return (
    <Command.Item value={value} keywords={keywords} onSelect={onRun} className={ITEM}>
      <span aria-hidden className="flex size-4 shrink-0 items-center justify-center text-muted-foreground">
        {icon}
      </span>
      <span className="flex min-w-0 flex-1 items-center gap-2">{children}</span>
      {end}
    </Command.Item>
  );
}

/** A titled group of a command list. */
export function CommandGroup({ heading, children }: { heading: string; children: ReactNode }) {
  return (
    <Command.Group heading={heading} className={GROUP}>
      {children}
    </Command.Group>
  );
}
