import { useTranslation } from "react-i18next";
import { useReturnFocus } from "@/shared/hooks/useReturnFocus";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { ConfirmDialog } from "@/shared/ui/molecules/confirm-dialog";
import { openWithSystem } from "../actions/documentActions";
import { escapeFromDocuments } from "../actions/documentPanels";
import { useDocumentsStore } from "../stores/documentsStore";

/**
 * Asks before the system opens a document a link led to, with its real path: the link may read as
 * another file. Mount once, at the app's root.
 */
export function OpenWithSystemDialog() {
  const { t } = useTranslation();
  const request = useDocumentsStore((s) => s.openRequest);
  const { onCloseAutoFocus } = useReturnFocus(request !== null, escapeFromDocuments);
  return (
    <ConfirmDialog
      open={request !== null}
      tone="default"
      title={t("documents.openRequest.title")}
      description={
        <>
          <span className="block">{t("documents.openRequest.body")}</span>
          <span className="mt-2 block max-h-40 overflow-auto rounded-sm bg-muted px-2 py-1 font-mono text-xs break-all text-foreground select-text">
            <VisibleText>{request?.path ?? ""}</VisibleText>
          </span>
        </>
      }
      cancelLabel={t("documents.openRequest.cancel")}
      confirmLabel={t("documents.openRequest.confirm")}
      onConfirm={() => {
        if (request) void openWithSystem(request.sessionId, request.path);
      }}
      onCancel={() => {
        useDocumentsStore.setState({ openRequest: null });
      }}
      onCloseAutoFocus={onCloseAutoFocus}
    />
  );
}
