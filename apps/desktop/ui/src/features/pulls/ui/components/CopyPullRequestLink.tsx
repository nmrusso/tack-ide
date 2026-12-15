import { Check, Copy } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { PullRequestStatus } from "@/features/pulls/domain/types";
import { isWebUrl } from "@/shared/adapters/opener";
import { useCopyToClipboard } from "@/shared/hooks/useCopyToClipboard";
import { cn } from "@/shared/lib/utils";
import { showToast } from "@/shared/state/toasts";
import { Button } from "@/shared/ui/atoms/button";

/**
 * Copies a pull request's address, the one GitHub gave and only when it is one the app would open
 * (http or https). It says so with a check mark and to screen readers; a copy that could not be made is
 * told in a toast.
 */
export function CopyPullRequestLink({ status, className }: { status: Pick<PullRequestStatus, "number" | "url">; className?: string }) {
  const { t } = useTranslation();
  const { copied, copy } = useCopyToClipboard();
  const label = t("pulls.copy.label", { number: status.number });

  const onCopy = async () => {
    // As the browser would read it: no line break left for the terminal it is pasted into.
    const done = isWebUrl(status.url) && (await copy(new URL(status.url).href));
    if (!done) showToast(t("pulls.copy.failed", { number: status.number }), "warning");
  };

  return (
    <>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={label}
        title={copied ? t("pulls.copy.copied") : label}
        data-copied={copied ? "" : undefined}
        onClick={() => void onCopy()}
        className={cn("text-muted-foreground hover:text-foreground", className)}
      >
        {copied ? <Check aria-hidden className="text-success" /> : <Copy aria-hidden />}
      </Button>
      <span role="status" className="sr-only">
        {copied && t("pulls.copy.copied")}
      </span>
    </>
  );
}
