import { useTranslation } from "react-i18next";
import { Badge } from "@/shared/ui/atoms/badge";
import { useDocumentsStore } from "../stores/documentsStore";

/** On the tab: how many new documents a session has that the tab has not shown; nothing when none. Read after the tab's name. */
export function NewDocumentsCount({ sessionId }: { sessionId: string | null }) {
  const { t } = useTranslation();
  const count = useDocumentsStore((s) => (sessionId === null ? 0 : (s.unseen[sessionId]?.length ?? 0)));
  if (count === 0) return null;
  return (
    <Badge tone="info" size="xs">
      <span aria-hidden>{count > 99 ? "99+" : count}</span>
      <span className="sr-only">, {t("documents.newCount", { count })}</span>
    </Badge>
  );
}
