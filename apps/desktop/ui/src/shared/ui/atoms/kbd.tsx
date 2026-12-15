import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";

interface KbdProps extends ComponentProps<"kbd"> {
  /** `muted` (default): the chip's own muted text; `inherit`: the surrounding text color. */
  tone?: "muted" | "inherit";
}

/** One key of a shortcut as a small chip. */
export function Kbd({ tone = "muted", className, ...props }: KbdProps) {
  return (
    <kbd
      className={cn(
        "rounded border border-border bg-muted px-1 font-mono text-[0.7rem]",
        tone === "muted" && "text-muted-foreground",
        className,
      )}
      {...props}
    />
  );
}

interface KbdGroupProps {
  /** The keys of one combination, in order (`["Ctrl", "Shift", "K"]`). */
  keys: readonly string[];
  /**
   * The whole combination for screen readers (`Ctrl+Shift+K`). Without it the chips are only seen,
   * not read (inside a control that names itself).
   */
  label?: string | undefined;
  className?: string | undefined;
}

/** A key combination as a row of chips; nothing for no keys. */
export function KbdGroup({ keys, label, className }: KbdGroupProps) {
  if (keys.length === 0) return null;
  return (
    <span
      className={cn("inline-flex items-center gap-0.5", className)}
      aria-label={label}
      aria-hidden={label === undefined ? true : undefined}
    >
      {keys.map((key) => (
        <Kbd key={key} aria-hidden>
          {key}
        </Kbd>
      ))}
    </span>
  );
}
