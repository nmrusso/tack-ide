import { Check, Copy } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useLanguageNoticeStore } from "@/features/language/ui/stores/languageNoticeStore";
import { useCopyToClipboard } from "@/shared/hooks/useCopyToClipboard";
import { Button } from "@/shared/ui/atoms/button";
import { Notice } from "@/shared/ui/molecules/notice";
import { languageIdForPath } from "../../domain/languageIds";

interface MissingLanguageServerNoticeProps {
  /** The session root the file's server would run in. */
  root: string;
  /** The file open in the editor. */
  path: string;
  className?: string;
}

/**
 * Tells the user the language server for this file is not installed, with the command to install it
 * and a button to copy that command. It never runs the command. Renders nothing otherwise.
 */
export function MissingLanguageServerNotice({ root, path, className }: MissingLanguageServerNoticeProps) {
  const { t } = useTranslation();
  const languageId = languageIdForPath(path);
  const notice = useLanguageNoticeStore((s) => (languageId ? s.noticeFor(root, languageId) : null));
  const dismiss = useLanguageNoticeStore((s) => s.dismiss);
  const { copied, copy } = useCopyToClipboard();

  if (notice?.status !== "notInstalled") return null;

  return (
    <Notice
      role="status"
      aria-label={t("language.notice.label")}
      title={t("language.notice.title", { program: notice.program })}
      dismissLabel={t("language.notice.dismiss")}
      onDismiss={() => {
        dismiss(root, notice.languageId);
      }}
      className={className}
    >
      <span className="text-muted-foreground">{t("language.notice.body")}</span>
      <div className="flex items-center gap-1">
        <code className="min-w-0 flex-1 truncate rounded bg-muted px-1.5 py-0.5 font-mono select-all">
          {notice.installCommand}
        </code>
        <Button
          variant="ghost"
          size="xs"
          aria-label={t("language.notice.copy")}
          title={t("language.notice.copy")}
          onClick={() => {
            void copy(notice.installCommand);
          }}
        >
          {copied ? <Check aria-hidden /> : <Copy aria-hidden />}
          {copied && <span>{t("language.notice.copied")}</span>}
        </Button>
      </div>
    </Notice>
  );
}
