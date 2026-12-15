import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";

const TONES = {
  muted: "text-muted-foreground",
  danger: "text-destructive",
} as const;

interface LabeledIconProps extends Omit<ComponentProps<"span">, "title"> {
  /** What the icon means, for screen readers (and the tooltip unless `title` says more). */
  label: string;
  /** A longer tooltip than the label. */
  title?: string;
  /** The icon's color; none: the surrounding one (or the icon's own). */
  tone?: keyof typeof TONES;
}

/** An icon that says something: an image named by its label, shown on hover. The icon is the child. */
export function LabeledIcon({ label, title, tone, className, children, ...props }: LabeledIconProps) {
  return (
    <span
      role="img"
      aria-label={label}
      title={title ?? label}
      className={cn("inline-flex shrink-0 items-center", tone !== undefined && TONES[tone], className)}
      {...props}
    >
      {children}
    </span>
  );
}
