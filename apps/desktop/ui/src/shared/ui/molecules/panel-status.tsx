import type { ReactNode } from "react";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";

/** "Try again": its label (translated by the caller) and what it does. */
export interface Retry {
  label: string;
  onRetry: () => void;
}

interface PanelStatusProps {
  /** `loading`: announced politely; `empty`: plain text; `error`: an alert, with `retry` when it can be retried. */
  state: "loading" | "empty" | "error";
  children: ReactNode;
  retry?: Retry | undefined;
  className?: string | undefined;
}

const MUTED = "text-xs text-muted-foreground";

/** A side panel's (or a list's) line instead of its content: loading, nothing to show, or why it failed. */
export function PanelStatus({ state, children, retry, className }: PanelStatusProps) {
  if (state === "loading") {
    return (
      <p role="status" className={cn(MUTED, className)}>
        {children}
      </p>
    );
  }
  if (state === "empty") return <p className={cn(MUTED, className)}>{children}</p>;
  return (
    <div role="alert" className={cn("flex items-center gap-2 text-xs text-destructive", className)}>
      <span className="min-w-0 flex-1">{children}</span>
      {retry && (
        <Button variant="outline" size="xs" onClick={retry.onRetry}>
          {retry.label}
        </Button>
      )}
    </div>
  );
}

/** "Live updates are off": what is shown stays, but no longer follows the disk; `retry` watches again. */
export function WatchOffNote({ children, retry, className }: {
  children: ReactNode;
  retry?: Retry | undefined;
  className?: string | undefined;
}) {
  return (
    <p role="note" className={cn("flex flex-wrap items-center gap-x-2", MUTED, className)}>
      <span>{children}</span>
      {retry && (
        <Button variant="link" size="xs" className="h-auto px-0 text-xs" onClick={retry.onRetry}>
          {retry.label}
        </Button>
      )}
    </p>
  );
}
