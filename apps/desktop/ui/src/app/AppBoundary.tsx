import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/shared/ui/atoms/button";
import { RenderBoundary } from "@/shared/ui/atoms/render-boundary";
import { StartOverButton } from "./StartOverButton";

/** The whole window when what it shows could not be drawn: what still works, and the ways back. */
function FailedWindow({ isDiff, onRetry }: { isDiff: boolean; onRetry: () => void }) {
  const { t } = useTranslation();
  return (
    <main role="alert" data-render-failed="window" className="flex h-full flex-col items-center justify-center gap-3 bg-background p-6 text-center">
      <h1 className="text-base font-semibold text-foreground">{t("app.failed.title")}</h1>
      <p className="max-w-md text-sm text-muted-foreground">{isDiff ? t("app.failed.bodyDiff") : t("app.failed.body")}</p>
      <div className="flex flex-wrap justify-center gap-2">
        <Button size="sm" onClick={onRetry}>
          {t("common.retry")}
        </Button>
        {!isDiff && <StartOverButton size="sm" onRetry={onRetry} />}
      </div>
    </main>
  );
}

/**
 * Around everything a window shows: the last boundary, for what no part of it contained. The
 * terminals' screens live outside React (`terminalPool`), so they are there again after either way back.
 */
export function AppBoundary({ isDiff = false, children }: { isDiff?: boolean; children: ReactNode }) {
  return <RenderBoundary fallback={(retry) => <FailedWindow isDiff={isDiff} onRetry={retry} />}>{children}</RenderBoundary>;
}
