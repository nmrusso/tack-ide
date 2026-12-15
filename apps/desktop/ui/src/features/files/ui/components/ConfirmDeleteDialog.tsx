import { useTranslation } from "react-i18next";
import type { DirectoryEntryView } from "@/bindings";
import { ConfirmDialog } from "@/shared/ui/molecules/confirm-dialog";

interface ConfirmDeleteDialogProps {
  /** The folder about to go to the trash; `null` keeps the dialog closed. */
  entry: DirectoryEntryView | null;
  onConfirm: (entry: DirectoryEntryView) => void;
  onCancel: () => void;
}

/** Asks before a folder goes to the system trash (files go without asking). */
export function ConfirmDeleteDialog({ entry, onConfirm, onCancel }: ConfirmDeleteDialogProps) {
  const { t } = useTranslation();
  return (
    <ConfirmDialog
      open={entry !== null}
      title={t("files.confirmDelete.title", { name: entry?.name ?? "" })}
      description={t("files.confirmDelete.body")}
      cancelLabel={t("files.confirmDelete.cancel")}
      confirmLabel={t("files.confirmDelete.confirm")}
      onConfirm={() => {
        if (entry) onConfirm(entry);
      }}
      onCancel={onCancel}
    />
  );
}
