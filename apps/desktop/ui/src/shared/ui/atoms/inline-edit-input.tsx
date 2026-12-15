import { useEffect, useRef, type InputHTMLAttributes, type KeyboardEvent } from "react";
import { cn } from "@/shared/lib/utils";

export interface InlineEditInputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "defaultValue" | "onChange" | "onKeyDown" | "onBlur" | "onFocus" | "autoFocus"> {
  /** Accessible name (what is being named). */
  label: string;
  value: string;
  onValueChange: (value: string) => void;
  /** `Enter`. */
  onSubmit: () => void;
  /** `Esc`. */
  onCancel: () => void;
  /** The field lost the focus. */
  onLeave?: () => void;
  /** Selected on focus: from the start to here (default: the whole value). */
  selectEnd?: number;
  /** Take the focus one tick after mounting (opened from a menu that still holds it this commit). */
  deferFocus?: boolean;
  /** More keys the field keeps from the page (`Enter` and `Esc` always stay). */
  stopKeys?: readonly string[];
}

/**
 * An inline name editor (a tree row, a sidebar item, a pane header): it opens focused with the name
 * (or `selectEnd` of it) selected, `Enter` submits, `Esc` cancels, leaving it is `onLeave`. What each
 * outcome means is the owner's.
 */
export function InlineEditInput({
  label,
  value,
  onValueChange,
  onSubmit,
  onCancel,
  onLeave,
  selectEnd,
  deferFocus = false,
  stopKeys = [],
  className,
  ...rest
}: InlineEditInputProps) {
  const ref = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!deferFocus) return;
    const timer = setTimeout(() => {
      ref.current?.focus();
    }, 0);
    return () => {
      clearTimeout(timer);
    };
  }, [deferFocus]);

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key !== "Enter" && event.key !== "Escape" && !stopKeys.includes(event.key)) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Enter") onSubmit();
    else if (event.key === "Escape") onCancel();
  };

  return (
    <input
      spellCheck={false}
      {...rest}
      ref={ref}
      aria-label={label}
      value={value}
      autoFocus={!deferFocus}
      onFocus={(event) => {
        event.currentTarget.setSelectionRange(0, selectEnd ?? event.currentTarget.value.length);
      }}
      onChange={(event) => {
        onValueChange(event.target.value);
      }}
      onKeyDown={onKeyDown}
      onBlur={onLeave}
      className={cn(
        "min-w-0 rounded-sm border border-ring bg-background px-1 text-foreground outline-none aria-invalid:border-destructive",
        className,
      )}
    />
  );
}
