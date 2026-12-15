import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";

/** What a status dot says by color. Features map their states onto these. */
export type StatusDotTone =
  | "success"
  | "warning"
  | "danger"
  | "info"
  | "info-outline"
  | "muted"
  | "faint"
  | "foreground"
  | "outline"
  | "none";

const TONES: Record<StatusDotTone, string> = {
  success: "bg-success",
  warning: "bg-warning",
  danger: "bg-destructive",
  info: "bg-sky-500",
  "info-outline": "border-[1.5px] border-sky-500 bg-transparent",
  muted: "bg-muted-foreground",
  faint: "bg-muted-foreground/50",
  foreground: "bg-foreground",
  outline: "border border-muted-foreground/60 bg-transparent",
  none: "bg-transparent",
};

/** The soft ring of a dot that asks for attention, in its tone's color. */
const HALOS: Record<StatusDotTone, string> = {
  success: "ring-success/30",
  warning: "ring-warning/30",
  danger: "ring-destructive/30",
  info: "ring-sky-500/30",
  "info-outline": "ring-sky-500/30",
  muted: "ring-muted-foreground/30",
  faint: "ring-muted-foreground/20",
  foreground: "ring-foreground/30",
  outline: "ring-muted-foreground/20",
  none: "ring-transparent",
};

/** How a feature shows one of its states as a dot (its state → style map holds these). */
export interface StatusDotStyle {
  tone: StatusDotTone;
  /** Pulses while something is in progress. */
  pulse?: boolean;
  /** A soft ring around it, for a state that asks for attention. */
  halo?: boolean;
}

interface StatusDotProps extends Partial<StatusDotStyle>, Omit<ComponentProps<"span">, "children"> {
  /** `sm` 6px (rows, lists), `md` 8px (headers). */
  size?: "sm" | "md";
  /** Names the dot (an image with this tooltip); without it the dot is decorative. */
  label?: string;
}

/**
 * A small colored dot for a status. Without `tone`, the color comes from `className` (a feature's
 * own theme token, such as the git decorations).
 */
export function StatusDot({ tone, pulse = false, halo = false, size = "sm", label, className, ...props }: StatusDotProps) {
  const named = label !== undefined;
  return (
    <span
      role={named ? "img" : undefined}
      aria-label={label}
      title={label}
      aria-hidden={named ? undefined : true}
      className={cn(
        "inline-block shrink-0 rounded-full",
        size === "sm" ? "size-1.5" : "size-2",
        tone !== undefined && TONES[tone],
        pulse && "animate-pulse",
        halo && ["ring-2", HALOS[tone ?? "none"]],
        className,
      )}
      {...props}
    />
  );
}
