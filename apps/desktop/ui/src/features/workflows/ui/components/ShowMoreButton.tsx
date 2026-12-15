import { useTranslation } from "react-i18next";
import { Button } from "@/shared/ui/atoms/button";

interface ShowMoreButtonProps {
  /** What the list has. */
  what: "tasks" | "taskLists" | "files" | "plans";
  /** How many are not drawn yet; with none there is no button. */
  hidden: number;
  onShowMore: () => void;
}

/** "Show more tasks (700 left)" at the end of the part of a long list that is drawn. */
export function ShowMoreButton({ what, hidden, onShowMore }: ShowMoreButtonProps) {
  const { t } = useTranslation();
  if (hidden === 0) return null;
  return (
    <Button variant="link" size="xs" className="h-auto self-start px-1 py-0.5" onClick={onShowMore}>
      {t(`workflows.more.${what}`, { count: hidden })}
    </Button>
  );
}
