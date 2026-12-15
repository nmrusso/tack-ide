import { Inbox } from "lucide-react";
import { useTranslation } from "react-i18next";
import { pendingCount } from "@/features/inbox/domain/requests";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { cn } from "@/shared/lib/utils";
import { useShortcutTitle } from "@/shared/shortcuts";

/** The status bar's inbox counter: how many requests wait, everywhere; a click opens (or closes) the inbox. */
export function InboxButton() {
  const { t } = useTranslation();
  const count = useInboxStore((s) => pendingCount(s.bySession));
  const label = count === 0 ? t("inbox.counter.none") : t("inbox.counter.count", { count });
  const title = useShortcutTitle(label, "inbox.open");
  return (
    <button
      type="button"
      aria-label={label}
      title={title}
      onClick={() => {
        const store = useInboxStore.getState();
        if (store.isOpen) store.close();
        else store.open();
      }}
      className={cn(
        "inline-flex shrink-0 items-center gap-1 rounded-sm px-1 hover:text-foreground",
        count > 0 && "bg-warning/15 font-medium text-warning hover:bg-warning/25 hover:text-warning",
      )}
    >
      <Inbox aria-hidden className="size-3.5" />
      {count > 0 && <span className="tabular-nums">{count}</span>}
    </button>
  );
}
