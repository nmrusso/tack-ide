import { Command } from "cmdk";
import type { ReactNode } from "react";
import { useReturnFocus } from "@/shared/hooks/useReturnFocus";
import { Dialog, DialogContent, DialogTitle } from "@/shared/ui/atoms/dialog";

export interface CommandDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** The dialog's (and its input's) accessible name. */
  title: string;
  placeholder: string;
  /** Accessible name of the list of items. */
  listLabel?: string;
  /** Something at the input's end: the shortcut that opens it. */
  hint?: ReactNode;
  /** Shown when the list has no item; without it, nothing is. */
  empty?: ReactNode;
  /** The arrows wrap around at the ends (default: they stop there). */
  loop?: boolean;
  /** `false`: the owner filters (a backend search) and the list shows its items as given. */
  shouldFilter?: boolean;
  /** The input's text, when the owner keeps it (with `onSearchChange`). */
  search?: string;
  onSearchChange?: (search: string) => void;
  /**
   * Where the keyboard goes on close. By default, back to what had it when the dialog opened; an
   * owner whose choices move the keyboard themselves passes its own (`useReturnFocus(open)`).
   */
  onCloseAutoFocus?: (event: Event) => void;
  /** The items (`CommandItem`, `CommandGroup`), rendered while the dialog is open. */
  children: ReactNode;
}

/**
 * A command list in a dialog floating at the top (cmdk): typing filters, the arrows move, `Enter` runs
 * the selected item, `Esc` closes. The item runs close it themselves.
 */
export function CommandDialog({
  open,
  onOpenChange,
  title,
  placeholder,
  listLabel,
  hint,
  empty,
  loop = false,
  shouldFilter = true,
  search,
  onSearchChange,
  onCloseAutoFocus,
  children,
}: CommandDialogProps) {
  const returnFocus = useReturnFocus(open);
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        position="top"
        data-slot="command-dialog"
        aria-describedby={undefined}
        onCloseAutoFocus={onCloseAutoFocus ?? returnFocus.onCloseAutoFocus}
        className="top-24 w-[40rem] max-w-[90vw] gap-0 overflow-hidden p-0"
      >
        <DialogTitle className="sr-only">{title}</DialogTitle>
        <Command label={title} shouldFilter={shouldFilter} vimBindings={false} loop={loop}>
          <div className="flex items-center gap-2 border-b border-border px-3">
            <Command.Input
              autoFocus
              aria-label={title}
              placeholder={placeholder}
              spellCheck={false}
              {...(search === undefined ? {} : { value: search })}
              {...(onSearchChange ? { onValueChange: onSearchChange } : {})}
              className="h-10 flex-1 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
            />
            {hint}
          </div>
          <Command.List {...(listLabel === undefined ? {} : { label: listLabel })} className="max-h-96 overflow-auto py-1">
            {empty !== undefined && (
              <Command.Empty className="px-3 py-2 text-sm text-muted-foreground">{empty}</Command.Empty>
            )}
            {open && children}
          </Command.List>
        </Command>
      </DialogContent>
    </Dialog>
  );
}
