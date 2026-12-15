import { useTranslation } from "react-i18next";
import type { PendingRequest } from "@/features/inbox/domain/types";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { PanelStatus } from "@/shared/ui/molecules/panel-status";

interface UnshownInboxItemProps {
  request: PendingRequest;
  sessionName: string;
  isCurrent: boolean;
  onRetry: () => void;
  onGoTo: (request: PendingRequest) => void;
}

/**
 * In place of a request that could not be drawn: it still waits, so it says so and goes to its
 * session, which shows it. The inbox's keys do not answer it: only an `InboxItem` counts as drawn.
 */
export function UnshownInboxItem({ request, sessionName, isCurrent, onRetry, onGoTo }: UnshownInboxItemProps) {
  const { t } = useTranslation();

  return (
    <li
      data-request-id={request.id}
      aria-current={isCurrent ? "true" : undefined}
      className={cn("flex flex-col items-start gap-2 rounded-md border border-border px-3 py-2", isCurrent && "border-primary/60")}
    >
      <PanelStatus state="error" retry={{ label: t("common.retry"), onRetry }}>
        {t("inbox.item.unshown")}
      </PanelStatus>
      <Button
        type="button"
        size="xs"
        onClick={() => {
          onGoTo(request);
        }}
      >
        {t("inbox.item.goToSession", { session: sessionName })}
      </Button>
    </li>
  );
}
