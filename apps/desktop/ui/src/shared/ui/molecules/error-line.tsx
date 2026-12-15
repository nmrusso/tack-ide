import type { ReactNode } from "react";
import { cn } from "@/shared/lib/utils";

export interface ErrorLineProps {
  /** What the field it explains points at (`aria-describedby`). */
  id?: string;
  /** Why it was refused; nothing renders without it. */
  children: ReactNode;
  className?: string;
}

/** A form's refusal, announced when it appears. */
export function ErrorLine({ id, children, className }: ErrorLineProps) {
  if (children === null || children === undefined || children === false || children === "") return null;
  return (
    <p id={id} role="alert" className={cn("text-sm text-destructive", className)}>
      {children}
    </p>
  );
}
