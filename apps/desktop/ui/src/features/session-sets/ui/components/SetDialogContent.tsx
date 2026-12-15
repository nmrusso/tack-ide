import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { focusActiveSession, sessionErrorText, type SessionErrorKind } from "@/features/sessions";
import { DialogContent } from "@/shared/ui/atoms/dialog";
import { ErrorLine } from "@/shared/ui/molecules/error-line";

/** Why a set's action was refused, for the dialog's error line. */
export function SetError({ id, error }: { id: string; error: SessionErrorKind | null }) {
  const { t } = useTranslation();
  return <ErrorLine id={id}>{error && sessionErrorText(t, error)}</ErrorLine>;
}

/** A dialog's content that sends the keyboard back to the active session's terminal once it closes. */
export function SetDialogContent({
  children,
  onOpenFocus,
}: {
  children: ReactNode;
  onOpenFocus?: () => HTMLElement | null;
}) {
  return (
    <DialogContent
      onOpenAutoFocus={(event) => {
        const target = onOpenFocus?.();
        if (!target) return;
        event.preventDefault();
        target.focus();
      }}
      onCloseAutoFocus={(event) => {
        event.preventDefault();
        focusActiveSession();
      }}
    >
      <DialogBoundary>{children}</DialogBoundary>
    </DialogContent>
  );
}
