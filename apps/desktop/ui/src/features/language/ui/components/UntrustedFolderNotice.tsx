import { ShieldAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useLanguageNoticeStore } from "@/features/language/ui/stores/languageNoticeStore";
import { TrustOffer, useFolderTrust, useProjectsStore } from "@/features/projects";
import { Notice } from "@/shared/ui/molecules/notice";
import { languageIdForPath } from "../../domain/languageIds";

interface UntrustedFolderNoticeProps {
  /** The session root the file's server would run in. */
  root: string;
  /** The file open in the editor. */
  path: string;
  /** The notice was answered (trusted or dismissed): the keyboard goes back to the editor. */
  onAnswered?: () => void;
  className?: string;
}

/**
 * Tells the user this file's language server is off because it would run code of a folder they have not
 * trusted, with a button to trust its project (which asks first). A folder in no project says how to
 * make it one instead. Dismissing it hides it for the whole project until the app restarts or the trust
 * is taken back. Renders nothing otherwise.
 */
export function UntrustedFolderNotice({ root, path, onAnswered, className }: UntrustedFolderNoticeProps) {
  const { t } = useTranslation();
  const languageId = languageIdForPath(path);
  const notice = useLanguageNoticeStore((s) => (languageId ? s.noticeFor(root, languageId) : null));
  const dismissTrust = useLanguageNoticeStore((s) => s.dismissTrust);
  const folder = useFolderTrust(root);
  const projectId = folder?.projectId ?? null;
  const dismissKey = projectId ?? root;
  const dismissedAt = useLanguageNoticeStore((s) => s.dismissedTrust[dismissKey]);
  const revokedAt = useProjectsStore((s) => s.revokedAt[dismissKey] ?? 0);
  const dismissed = dismissedAt !== undefined && dismissedAt >= revokedAt;

  if (notice?.status !== "untrusted" || folder === undefined || folder?.trusted || dismissed) return null;

  return (
    <Notice
      role="status"
      icon={ShieldAlert}
      title={t("language.untrusted.title")}
      dismissLabel={projectId === null ? t("language.untrusted.dismissFolder") : t("language.untrusted.dismiss")}
      onDismiss={() => {
        dismissTrust(dismissKey, useProjectsStore.getState().trustRevision);
        onAnswered?.();
      }}
      className={className}
    >
      <span className="text-muted-foreground">{t("language.untrusted.body", { program: notice.program })}</span>
      <TrustOffer path={root} folder={folder} onConfirmed={onAnswered} />
    </Notice>
  );
}
