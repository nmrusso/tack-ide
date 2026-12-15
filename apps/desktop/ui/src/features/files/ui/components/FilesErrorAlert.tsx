import { useTranslation } from "react-i18next";
import type { FilesError } from "../../domain/types";
import { cn } from "@/shared/lib/utils";
import { Alert } from "@/shared/ui/molecules/alert";

interface FilesErrorAlertProps {
  error: FilesError | null;
  onDismiss?: () => void;
  className?: string;
}

/** Why a files action failed, in the user's words (never the backend's raw message). */
export function FilesErrorAlert({ error, onDismiss, className }: FilesErrorAlertProps) {
  const { t } = useTranslation();
  if (!error) return null;
  return (
    <Alert className={cn("px-2 py-1.5", className)} dismissLabel={t("files.errors.dismiss")} onDismiss={onDismiss}>
      {t(`files.errors.${error.kind}`)}
    </Alert>
  );
}
