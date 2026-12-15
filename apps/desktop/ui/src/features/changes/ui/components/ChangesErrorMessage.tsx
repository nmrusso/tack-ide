import { useTranslation } from "react-i18next";
import type { ChangesErrorReason } from "@/features/changes/domain/types";
import { NeedsTrustMessage } from "./NeedsTrustMessage";
import { Alert } from "@/shared/ui/molecules/alert";

interface ChangesErrorMessageProps {
  reason: ChangesErrorReason;
  /** The folders that were read, one or two (a comparison's). */
  directories: readonly [string, (string | undefined)?];
  onRetry: () => void;
}

/**
 * Why the changes (or a diff) could not be read, in the user's words (never the backend's raw text),
 * with "Try again"; when they need the folder to be trusted, with the offer to trust it instead.
 */
export function ChangesErrorMessage({ reason, directories, onRetry }: ChangesErrorMessageProps) {
  const { t } = useTranslation();
  if (reason === "needsTrust") return <NeedsTrustMessage directories={directories} onRetry={onRetry} />;
  return (
    <Alert action={{ label: t("common.retry"), onClick: onRetry }}>{t(`changes.errors.${reason}`)}</Alert>
  );
}
