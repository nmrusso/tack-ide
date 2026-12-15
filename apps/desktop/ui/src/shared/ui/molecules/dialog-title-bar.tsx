import { XIcon } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { DialogClose, DialogDescription, DialogTitle } from "@/shared/ui/atoms/dialog";

export interface DialogTitleBarProps {
  title: ReactNode;
  description: ReactNode;
  /** Accessible name (and tooltip) of the close button. */
  closeLabel: string;
  /** Shown right after the title (its shortcut, a count). */
  aside?: ReactNode;
  className?: string;
}

/** A floating dialog's header: a compact title with what sits by it, a description, and a close button. */
export function DialogTitleBar({ title, description, closeLabel, aside, className }: DialogTitleBarProps) {
  return (
    <div data-slot="dialog-title-bar" className={cn("flex items-start gap-2", className)}>
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <div className="flex items-center gap-2">
          <DialogTitle className="text-sm font-semibold">{title}</DialogTitle>
          {aside}
        </div>
        <DialogDescription className="text-xs">{description}</DialogDescription>
      </div>
      <DialogClose asChild>
        <Button variant="ghost" size="icon-xs" aria-label={closeLabel} title={closeLabel}>
          <XIcon aria-hidden />
        </Button>
      </DialogClose>
    </div>
  );
}
