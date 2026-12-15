import { useTranslation } from "react-i18next";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { Alert } from "@/shared/ui/molecules/alert";

/** Why the last open/close failed, in the user's words (never the backend's raw message). */
export function ProjectErrorAlert({ className }: { className?: string }) {
  const { t } = useTranslation();
  const error = useProjectsStore((s) => s.error);
  const dismiss = useProjectsStore((s) => s.dismissError);
  if (!error) return null;

  return (
    <Alert
      className={className}
      title={error.action === "open" ? t("projects.errors.openTitle") : t("projects.errors.closeTitle")}
      detail={error.path && <code className="truncate font-mono text-muted-foreground">{error.path}</code>}
      dismissLabel={t("projects.errors.dismiss")}
      onDismiss={dismiss}
    >
      {t(`projects.errors.${error.kind}`)}
    </Alert>
  );
}
