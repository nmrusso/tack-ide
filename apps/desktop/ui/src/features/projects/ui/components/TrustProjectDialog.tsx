import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { useReturnFocus } from "@/shared/hooks/useReturnFocus";
import { useDialogOverlay } from "@/shared/state/overlays";
import { ConfirmDialog } from "@/shared/ui/molecules/confirm-dialog";

interface TrustProjectDialogProps {
  open: boolean;
  /** The project's name. */
  project: string;
  onConfirm: () => void;
  onClose: () => void;
  /** After confirming, the keyboard goes here; without it (and on Cancel), back to where it was. */
  onConfirmed?: (() => void) | undefined;
}

/** Asks before trusting a project: what it lets run, what it covers and what does not depend on it. */
export function TrustProjectDialog({ open, project, onConfirm, onClose, onConfirmed }: TrustProjectDialogProps) {
  const { t } = useTranslation();
  const returnFocus = useReturnFocus(open);
  const confirmed = useRef(false);
  useDialogOverlay("project-trust", open);

  return (
    <ConfirmDialog
      open={open}
      tone="default"
      title={t("projects.trust.confirm.title", { project })}
      description={
        <>
          {t("projects.trust.confirm.body")}
          <span className="mt-2 block">{t("projects.trust.confirm.scope")}</span>
        </>
      }
      cancelLabel={t("projects.trust.confirm.cancel")}
      confirmLabel={t("projects.trust.confirm.accept")}
      onConfirm={() => {
        confirmed.current = true;
        onConfirm();
      }}
      onCancel={onClose}
      onCloseAutoFocus={(event) => {
        const leaves = confirmed.current && onConfirmed !== undefined;
        confirmed.current = false;
        if (leaves) returnFocus.forget();
        returnFocus.onCloseAutoFocus(event);
        if (leaves) onConfirmed();
      }}
    />
  );
}
