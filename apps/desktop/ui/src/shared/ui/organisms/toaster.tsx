import { TriangleAlert, X } from "lucide-react";
import type { Ref } from "react";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";

/** A short message in the corner; `warning` for something the user should know. */
export interface ToasterItem {
  id: number;
  tone: "info" | "warning";
  /** Already in the user's language. */
  message: string;
  /** What it offers to do about it. */
  action?: { label: string; run: () => void };
}

export interface ToasterProps {
  /** The region's accessible name. */
  label: string;
  /** Name (and tooltip) of each toast's dismiss button. */
  dismissLabel: string;
  toasts: readonly ToasterItem[];
  onDismiss: (id: number) => void;
  /** The region's element (the owner may keep native views from covering it). */
  ref?: Ref<HTMLElement>;
}

/**
 * The toasts, stacked in the bottom-right corner above the status bar; each can be dismissed, and goes
 * once its action is taken.
 */
export function Toaster({ label, dismissLabel, toasts, onDismiss, ref }: ToasterProps) {
  return (
    <section
      ref={ref}
      aria-label={label}
      className="pointer-events-none fixed right-3 bottom-8 z-50 flex w-80 flex-col gap-2"
    >
      {toasts.map((toast) => (
        <div
          key={toast.id}
          role="status"
          data-tone={toast.tone}
          className={cn(
            "pointer-events-auto flex items-start gap-2 rounded-md border bg-card px-3 py-2 text-xs text-card-foreground shadow-md",
            toast.tone === "warning" ? "border-warning/60" : "border-border",
          )}
        >
          {toast.tone === "warning" && <TriangleAlert aria-hidden className="mt-0.5 size-3.5 shrink-0 text-warning" />}
          <span className="min-w-0 flex-1 whitespace-pre-line">{toast.message}</span>
          {toast.action && (
            <Button
              variant="outline"
              size="xs"
              onClick={() => {
                onDismiss(toast.id);
                toast.action?.run();
              }}
            >
              {toast.action.label}
            </Button>
          )}
          <Button
            variant="ghost"
            size="icon-xs"
            aria-label={dismissLabel}
            title={dismissLabel}
            onClick={() => {
              onDismiss(toast.id);
            }}
          >
            <X aria-hidden />
          </Button>
        </div>
      ))}
    </section>
  );
}
