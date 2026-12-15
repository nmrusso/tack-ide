import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { DialogClose, DialogTitle } from "@/shared/ui/atoms/dialog";
import { RenderBoundary } from "@/shared/ui/atoms/render-boundary";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";

/** What failed, in the message's words; `floating`: something with no place of its own (a closed dialog). */
type WindowPart = "panel" | "pane" | "part" | "floating";

interface PartBoundaryProps {
  part: WindowPart;
  /** What the part shows: it is drawn again when any of these changes (else with "Try again"). */
  resetKeys?: readonly unknown[];
  /** Another way back, under the message; `retry` draws the part again. */
  wayBack?: (retry: () => void) => ReactNode;
  className?: string;
  children: ReactNode;
}

const PLACE: Record<WindowPart, string> = {
  panel: "p-3",
  pane: "h-full content-center bg-background p-4",
  part: "px-2 py-1",
  floating: "fixed bottom-10 left-1/2 z-50 -translate-x-1/2 rounded-md border border-border bg-card px-3 py-2 shadow-lg",
};

/**
 * Keeps a part of the window that cannot be drawn from taking the rest with it (TECHNICAL.md §5,
 * Render errors): its place says so, with "Try again".
 */
export function PartBoundary({ part, resetKeys, wayBack, className, children }: PartBoundaryProps) {
  const { t } = useTranslation();
  return (
    <RenderBoundary
      resetKeys={resetKeys}
      fallback={(retry) => (
        <div data-render-failed={part} className={cn(PLACE[part], className)}>
          <PanelStatus state="error" retry={{ label: t("common.retry"), onRetry: retry }}>
            {t(`layout.failed.${part === "floating" ? "part" : part}`)}
          </PanelStatus>
          {wayBack && <div className="mt-2">{wayBack(retry)}</div>}
        </div>
      )}
    >
      {children}
    </RenderBoundary>
  );
}

interface DialogBoundaryProps {
  /** The title is outside (it stays); without it, the message names the dialog. */
  hasTitle?: boolean;
  resetKeys?: readonly unknown[];
  children: ReactNode;
}

/** The same for a dialog's body: the dialog stays open, with "Try again" and a way to close it. */
export function DialogBoundary({ hasTitle = false, resetKeys, children }: DialogBoundaryProps) {
  const { t } = useTranslation();
  const message = t("layout.failed.dialog");
  return (
    <RenderBoundary
      resetKeys={resetKeys}
      fallback={(retry) => (
        <div data-render-failed="dialog" className="flex items-center gap-2 p-3">
          {!hasTitle && <DialogTitle className="sr-only">{message}</DialogTitle>}
          <PanelStatus state="error" retry={{ label: t("common.retry"), onRetry: retry }} className="flex-1">
            {message}
          </PanelStatus>
          <DialogClose asChild>
            <Button variant="ghost" size="xs">
              {t("layout.failed.close")}
            </Button>
          </DialogClose>
        </div>
      )}
    >
      {children}
    </RenderBoundary>
  );
}
