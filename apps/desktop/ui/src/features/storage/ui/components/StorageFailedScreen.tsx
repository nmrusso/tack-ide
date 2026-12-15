import { DatabaseZap } from "lucide-react";
import { useId, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useStorageStore } from "@/features/storage/ui/stores/storageStore";
import { Button } from "@/shared/ui/atoms/button";

function Detail({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1">
      <dt className="text-xs font-medium text-muted-foreground">{label}</dt>
      <dd className="font-mono text-xs break-all select-text">{children}</dd>
    </div>
  );
}

/**
 * Blocking screen of a failed database startup (TECHNICAL.md §6.1): what went wrong and where the
 * data, the restored backup and the logs are. "Continue without saving" lets the app run with
 * nothing saved (the banner keeps saying so).
 */
export function StorageFailedScreen() {
  const { t } = useTranslation();
  const titleId = useId();
  const status = useStorageStore((s) => s.status);
  const continueWithoutSaving = useStorageStore((s) => s.continueWithoutSaving);
  if (status?.kind !== "failed") return null;

  return (
    <main
      aria-labelledby={titleId}
      className="flex h-full items-center justify-center overflow-auto bg-background p-6 text-foreground"
    >
      <div className="flex w-full max-w-xl flex-col gap-4">
        <div className="flex items-center gap-3">
          <DatabaseZap aria-hidden className="size-6 shrink-0 text-destructive" />
          <h1 id={titleId} className="text-xl font-semibold">
            {t("storage.failed.title")}
          </h1>
        </div>
        <p className="text-sm text-muted-foreground">{t("storage.failed.body")}</p>
        <dl className="flex flex-col gap-3 rounded-md border border-border bg-card p-4">
          <Detail label={t("storage.failed.error")}>{status.error}</Detail>
          {status.restoredBackupPath && (
            <Detail label={t("storage.failed.restoredBackup")}>{status.restoredBackupPath}</Detail>
          )}
          {status.databasePath && <Detail label={t("storage.failed.database")}>{status.databasePath}</Detail>}
          {status.logDir && <Detail label={t("storage.failed.logs")}>{status.logDir}</Detail>}
        </dl>
        <div className="flex justify-end">
          {/* The only action: the keyboard lands on it. */}
          <Button autoFocus onClick={continueWithoutSaving}>
            {t("storage.failed.continue")}
          </Button>
        </div>
      </div>
    </main>
  );
}
