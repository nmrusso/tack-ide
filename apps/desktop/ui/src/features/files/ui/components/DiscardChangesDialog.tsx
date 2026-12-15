import { useTranslation } from "react-i18next";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { baseName } from "@/shared/lib/paths";
import { ConfirmDialog } from "@/shared/ui/molecules/confirm-dialog";

/**
 * Asks before a file with unsaved changes closes (its pane's close button, `Ctrl+Shift+X`). Mount
 * once, at the app's root.
 */
export function DiscardChangesDialog() {
  const { t } = useTranslation();
  const closing = useEditorStore((s) => s.closeRequest);
  return (
    <ConfirmDialog
      open={closing !== null}
      title={t("files.editor.discard.title", { name: closing ? baseName(closing) : "" })}
      description={t("files.editor.discard.body")}
      cancelLabel={t("files.editor.discard.cancel")}
      confirmLabel={t("files.editor.discard.confirm")}
      onConfirm={() => {
        if (closing) useEditorStore.getState().close(closing);
      }}
      onCancel={() => {
        useEditorStore.getState().cancelClose();
      }}
    />
  );
}
