import { cn } from "@/shared/lib/utils";

interface ProgressBarProps {
  /** Its accessible name. */
  label: string;
  /** How far along, out of `max`; `null` while unknown (the bar pulses). */
  value: number | null;
  /** The value of a full bar (default 100). */
  max?: number;
  /** The value in words for screen readers (`3 of 8 tasks done`). */
  valueText?: string | undefined;
  /** Sizes the track (`flex-1`, `w-48`). */
  className?: string | undefined;
}

/** A thin progress bar; the fill stays between empty and full. */
export function ProgressBar({ label, value, max = 100, valueText, className }: ProgressBarProps) {
  const percent = value === null ? null : max <= 0 ? 0 : Math.min(100, Math.max(0, Math.round((value / max) * 100)));
  return (
    <div
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={max}
      aria-valuenow={value ?? undefined}
      aria-valuetext={valueText}
      className={cn("h-1.5 overflow-hidden rounded-full bg-muted", className)}
    >
      {percent === null ? (
        <div className="h-full w-full animate-pulse bg-primary/60" />
      ) : (
        <div className="h-full rounded-full bg-primary transition-[width]" style={{ width: `${String(percent)}%` }} />
      )}
    </div>
  );
}
