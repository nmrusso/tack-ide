import { TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Notice } from "@/shared/ui/molecules/notice";
import { isSavingOff } from "../../domain/storageState";
import { useStorageStore } from "../stores/storageStore";

/**
 * Strip above the app while nothing is saved: the database was written by a newer app (opened
 * read-only), or it failed to open and the user continued without saving.
 */
export function StorageReadOnlyBanner() {
  const { t } = useTranslation();
  const status = useStorageStore((s) => s.status);
  const savingOff = useStorageStore(isSavingOff);
  if (!savingOff || !status) return null;

  return (
    <Notice role="status" layout="banner" tone="warning" icon={TriangleAlert} title={t("storage.banner.label")}>
      {status.kind === "newerThanApp" ? (
        <>
          <span>{t("storage.banner.newerThanApp")}</span>
          <span className="text-muted-foreground">
            {t("storage.banner.versions", {
              databaseVersion: status.databaseVersion,
              appVersion: status.appVersion,
            })}
          </span>
        </>
      ) : (
        <span>{t("storage.banner.failed")}</span>
      )}
    </Notice>
  );
}
