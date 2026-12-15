import { useTranslation } from "react-i18next";
import { Alert } from "@/shared/ui/molecules/alert";
import type { WorkflowError } from "@/features/workflows/domain/types";

/** Kinds whose backend message is the useful part (it says what is wrong with the profile). */
const SHOWS_DETAIL: ReadonlySet<WorkflowError["kind"]> = new Set(["invalidProfile", "unsupportedVersion"]);

interface WorkflowErrorNoticeProps {
  error: WorkflowError;
  onRetry?: () => void;
}

/** Why the workflow cannot be shown, in the user's words; the profile's own errors keep their detail. */
export function WorkflowErrorNotice({ error, onRetry }: WorkflowErrorNoticeProps) {
  const { t } = useTranslation();
  return (
    <Alert
      title={t("workflows.errors.title")}
      detail={
        SHOWS_DETAIL.has(error.kind) && (
          <pre className="whitespace-pre-wrap break-words rounded bg-muted px-2 py-1 font-mono text-muted-foreground">
            {error.message}
          </pre>
        )
      }
      action={onRetry && { label: t("common.retry"), onClick: onRetry }}
    >
      {t(`workflows.errors.${error.kind}`)}
    </Alert>
  );
}
