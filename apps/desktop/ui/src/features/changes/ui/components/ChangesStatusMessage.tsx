import { useTranslation } from "react-i18next";
import type { ChangesErrorReason, LoadStatus } from "@/features/changes/domain/types";
import { useChangesStore } from "@/features/changes/ui/stores/changesStore";
import { ChangesErrorMessage } from "./ChangesErrorMessage";

interface ChangesStatusMessageProps {
  status: LoadStatus;
  error: ChangesErrorReason | null;
  onRetry: () => void;
}

/** What a view of the shown folder says while it has nothing to list: reading, outside git, or why it failed. */
export function ChangesStatusMessage({ status, error, onRetry }: ChangesStatusMessageProps) {
  const { t } = useTranslation();
  const directory = useChangesStore((s) => s.directory);
  if (status === "failed" && error === "notAGitRepository") {
    return <p className="text-xs text-muted-foreground">{t("changes.errors.notAGitRepository")}</p>;
  }
  if (status === "failed" && error && directory !== null) {
    return <ChangesErrorMessage reason={error} directories={[directory]} onRetry={onRetry} />;
  }
  return <p className="text-xs text-muted-foreground">{t("changes.panel.loading")}</p>;
}
