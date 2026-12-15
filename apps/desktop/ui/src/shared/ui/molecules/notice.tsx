import { useId, type HTMLAttributes, type ReactNode } from "react";
import { X, type LucideIcon } from "lucide-react";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";

/** `banner`: a strip across the top of an area; `card`: a bordered box; `inline`: a short mark in a line of text. */
type NoticeLayout = "banner" | "card" | "inline";
type NoticeTone = "neutral" | "warning";

type NoticeProps = Omit<HTMLAttributes<HTMLElement>, "title"> & {
  layout?: NoticeLayout | undefined;
  tone?: NoticeTone | undefined;
  icon?: LucideIcon | undefined;
  /** Heading of a banner or card; it names the notice unless `aria-label` does. */
  title?: ReactNode;
  /** The close button's accessible name; without it (or `onDismiss`) there is no close button. */
  dismissLabel?: string | undefined;
  onDismiss?: (() => void) | undefined;
};

const BOX: Record<NoticeLayout, string> = {
  banner: "flex items-start gap-2 border-b border-border px-3 py-1.5 text-xs text-foreground",
  card: "flex items-start gap-2 rounded-md border border-border bg-card px-3 py-2 text-xs text-card-foreground",
  inline: "flex items-center gap-1 text-xs",
};

const TONE: Record<NoticeLayout, Record<NoticeTone, string>> = {
  banner: { neutral: "bg-muted/40", warning: "bg-warning/15" },
  card: { neutral: "", warning: "border-warning/50" },
  inline: { neutral: "text-muted-foreground", warning: "text-warning" },
};

const ICON_TONE: Record<NoticeTone, string> = {
  neutral: "text-muted-foreground",
  warning: "text-warning",
};

/**
 * Something worth knowing that is not an error (saving is off, a tool is missing, a version is
 * untested, a convention was detected). Its role comes from the caller (`status` for one that
 * appears on its own, `note` for one that is part of the page); every text comes translated.
 */
export function Notice({
  layout = "card",
  tone = "neutral",
  icon: Icon,
  title,
  dismissLabel,
  onDismiss,
  className,
  children,
  ...props
}: NoticeProps) {
  const titleId = useId();
  if (layout === "inline") {
    return (
      <span className={cn(BOX.inline, TONE.inline[tone], className)} {...props}>
        {Icon && <Icon aria-hidden className="size-3 shrink-0" />}
        {children}
      </span>
    );
  }
  const named = title !== undefined && props["aria-label"] === undefined && props["aria-labelledby"] === undefined;
  return (
    <div
      aria-labelledby={named ? titleId : undefined}
      className={cn(BOX[layout], TONE[layout][tone], className)}
      {...props}
    >
      {Icon && <Icon aria-hidden className={cn("mt-0.5 size-3.5 shrink-0", ICON_TONE[tone])} />}
      <div className={cn("flex min-w-0 flex-1 flex-col", layout === "banner" ? "gap-0.5" : "gap-1")}>
        {title !== undefined && (
          <strong id={titleId} className="font-semibold">
            {title}
          </strong>
        )}
        {children}
      </div>
      {dismissLabel && onDismiss && (
        <Button variant="ghost" size="icon-xs" aria-label={dismissLabel} title={dismissLabel} onClick={onDismiss}>
          <X aria-hidden />
        </Button>
      )}
    </div>
  );
}
