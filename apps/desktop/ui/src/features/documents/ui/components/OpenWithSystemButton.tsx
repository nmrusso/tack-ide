import { ExternalLink } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { UnshownActionProps } from "@/features/files";
import { Button } from "@/shared/ui/atoms/button";
import { documentAt } from "../../domain/documentList";
import { opensWithSystem } from "../../domain/systemDocuments";
import { openWithSystem } from "../actions/documentActions";
import { useDocumentsStore } from "../stores/documentsStore";

/** Opens a document of a session with the system's program for it; nothing for a file the system is not given. */
export function OpenWithSystemButton({ sessionId, path, variant }: { sessionId: string; path: string; variant: "ghost" | "outline" }) {
  const { t } = useTranslation();
  if (!opensWithSystem(path)) return null;
  return (
    <Button
      variant={variant}
      size="xs"
      onClick={() => {
        void openWithSystem(sessionId, path);
      }}
    >
      <ExternalLink aria-hidden />
      {t("documents.menu.openWithSystem")}
    </Button>
  );
}

/** The same for a file the editor does not show (its slot), when it is a document of a session: the backend opens no other. */
export function OpenUnshownFile({ path }: UnshownActionProps) {
  const sessionId = useDocumentsStore((s) => Object.keys(s.lists).find((id) => documentAt(s.lists[id] ?? [], path)) ?? null);
  return sessionId === null ? null : <OpenWithSystemButton sessionId={sessionId} path={path} variant="outline" />;
}
