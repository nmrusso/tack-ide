import { ShieldAlert } from "lucide-react";
import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { TrustOffer, useFolderTrust } from "@/features/projects";
import { Button } from "@/shared/ui/atoms/button";
import { Notice } from "@/shared/ui/molecules/notice";

interface NeedsTrustMessageProps {
  /** The folders the changes are read from, one or two (a comparison's). */
  directories: readonly [string, (string | undefined)?];
  onRetry: () => void;
}

/**
 * The changes (or a diff) cannot be read because the folder is not trusted: why, and the offer to
 * trust its project. Trusting reads them again (`reloadAfterTrustChange`); "Try again" shows only when
 * the folder is trusted already, or nobody can say.
 */
export function NeedsTrustMessage({ directories: [first, second = first], onRetry }: NeedsTrustMessageProps) {
  const { t } = useTranslation();
  const firstFolder = useFolderTrust(first);
  const secondFolder = useFolderTrust(second);
  const [path, folder] = firstFolder?.trusted ? [second, secondFolder] : [first, firstFolder];
  /** The panel or pane around it, which keeps the keyboard once this message goes. */
  const around = useRef<HTMLElement | null>(null);

  return (
    <div
      ref={(element) => {
        if (element) around.current = element.parentElement?.closest<HTMLElement>("[tabindex]") ?? null;
      }}
    >
      <Notice role="status" icon={ShieldAlert} title={t("changes.needsTrust.title")}>
        <span className="text-muted-foreground">{t("changes.errors.needsTrust")}</span>
        <TrustOffer path={path} folder={folder} onConfirmed={() => around.current?.focus()} />
        {(folder === null || folder?.trusted) && (
          <Button variant="outline" size="xs" className="self-start" onClick={onRetry}>
            {t("common.retry")}
          </Button>
        )}
      </Notice>
    </div>
  );
}
