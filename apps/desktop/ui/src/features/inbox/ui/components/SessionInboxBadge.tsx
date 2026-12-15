import { Inbox } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useInboxStore, useSessionPendingCount } from "@/features/inbox/ui/stores/inboxStore";
import { cn } from "@/shared/lib/utils";
import { shortcutTitle, useShortcutHint } from "@/shared/shortcuts";
import { Badge } from "@/shared/ui/atoms/badge";

interface SessionInboxBadgeProps {
  sessionId: string;
  /** Only this subagent's requests (its sidebar row). */
  agentId?: string;
  className?: string;
}

/**
 * The requests waiting in a session (or one of its subagents) for its sidebar row: hidden while
 * none waits; a click opens the inbox on the first of them.
 */
export function SessionInboxBadge({ sessionId, agentId, className }: SessionInboxBadgeProps) {
  const { t } = useTranslation();
  const count = useSessionPendingCount(sessionId, agentId);
  const keys = useShortcutHint("inbox.open");
  if (count === 0) return null;
  const label = t("inbox.badge.label", { count });
  return (
    <Badge asChild tone="warning" className={cn("hover:bg-warning/25", className)}>
      <button
        type="button"
        aria-label={label}
        title={shortcutTitle(t, label, keys)}
        onClick={() => {
          const { bySession, open } = useInboxStore.getState();
          const first = (bySession[sessionId] ?? []).find((r) => agentId === undefined || r.agentId === agentId);
          open(first ? { sessionId, requestId: first.id } : { sessionId });
        }}
      >
        <Inbox aria-hidden className="size-3" />
        {count}
      </button>
    </Badge>
  );
}
