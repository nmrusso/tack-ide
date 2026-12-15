import { RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { usePullsStore } from "@/features/pulls/ui/stores/pullsStore";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";

/** Asks GitHub now about the pull request of the worktree at `root`. */
export function RefreshPullRequest({ root, className }: { root: string; className?: string }) {
  const { t } = useTranslation();
  const isRefreshing = usePullsStore((s) => s.refreshing[root] === true);
  return (
    <Button
      variant="ghost"
      size="icon-xs"
      aria-label={t("pulls.detail.refresh")}
      title={t("pulls.detail.refresh")}
      aria-busy={isRefreshing}
      onClick={() => void usePullsStore.getState().refresh(root)}
      className={cn("text-muted-foreground hover:text-foreground", className)}
    >
      <RefreshCw aria-hidden className={isRefreshing ? "animate-spin" : undefined} />
    </Button>
  );
}
