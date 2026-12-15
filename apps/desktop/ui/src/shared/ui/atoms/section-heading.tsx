import type { ReactNode } from "react";
import { cn } from "@/shared/lib/utils";

/** The colors a panel's sections tell apart by (theme tokens `--section-<tone>`, light and dark). */
export type SectionTone = "amber" | "blue" | "violet" | "green" | "teal" | "rose" | "slate";

const TONES: Record<SectionTone, string> = {
  amber: "border-section-amber bg-section-amber/12",
  blue: "border-section-blue bg-section-blue/12",
  violet: "border-section-violet bg-section-violet/12",
  green: "border-section-green bg-section-green/12",
  teal: "border-section-teal bg-section-teal/12",
  rose: "border-section-rose bg-section-rose/12",
  slate: "border-section-slate bg-section-slate/12",
};

interface SectionHeadingProps {
  tone: SectionTone;
  children: ReactNode;
  /** How many items the section has, at the end of the heading. */
  count?: number;
  className?: string;
}

/**
 * A section's heading in a side panel: a strip tinted with the section kind's color and an accent
 * bar, so sections read apart at a glance (Uncommitted vs On the branch, Tasks vs Documents). The
 * text keeps the foreground color over the light tint (AA contrast in both themes).
 */
export function SectionHeading({ tone, children, count, className }: SectionHeadingProps) {
  return (
    <h3
      data-section-tone={tone}
      className={cn(
        "flex min-w-0 items-center justify-between gap-2 rounded-sm border-l-2 px-1.5 py-0.5 text-xs font-semibold tracking-wide text-foreground uppercase",
        TONES[tone],
        className,
      )}
    >
      {children}
      {count !== undefined && <span className="font-mono font-normal text-foreground/80">{count}</span>}
    </h3>
  );
}
