import type { ComponentProps, ReactNode } from "react";
import { X } from "lucide-react";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";

type AlertProps = Omit<ComponentProps<"div">, "title" | "role"> & {
  /** A short heading above the message ("Could not open the folder"). */
  title?: ReactNode;
  /** More about it, below the message (a path, the backend's reason in a block). */
  detail?: ReactNode;
  /** One button under the message, usually "Try again". */
  action?: { label: string; onClick: () => void } | undefined;
  /** The close button's accessible name; without it (or `onDismiss`) there is no close button. */
  dismissLabel?: string | undefined;
  onDismiss?: (() => void) | undefined;
};

/**
 * Why something failed, in the user's words: a bordered box read out as an alert. The caller
 * translates every text; the box only lays it out.
 */
export function Alert({ title, detail, action, dismissLabel, onDismiss, className, children, ...props }: AlertProps) {
  return (
    <div
      role="alert"
      className={cn(
        "flex items-start gap-2 rounded-md border border-destructive/50 bg-card px-3 py-2 text-xs text-card-foreground",
        className,
      )}
      {...props}
    >
      <div className="flex min-w-0 flex-1 flex-col gap-1.5">
        {title && <strong className="font-semibold">{title}</strong>}
        <span className="break-words">{children}</span>
        {detail}
        {action && (
          <Button variant="outline" size="xs" className="self-start" onClick={action.onClick}>
            {action.label}
          </Button>
        )}
      </div>
      {dismissLabel && onDismiss && (
        <Button variant="ghost" size="icon-xs" aria-label={dismissLabel} title={dismissLabel} onClick={onDismiss}>
          <X aria-hidden />
        </Button>
      )}
    </div>
  );
}
