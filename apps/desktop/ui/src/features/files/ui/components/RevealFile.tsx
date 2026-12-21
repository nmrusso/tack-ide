import { FolderOpen } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { revealInSystem } from "../../adapters/filesApi";
import { Button } from "@/shared/ui/atoms/button";

export function RevealFile({ root, path }: { root: string; path: string }) {
  const { t } = useTranslation();
  const [failed, setFailed] = useState(false);
  return (
    <>
      <Button size="xs" variant="ghost" title={path} aria-label={t("files.menu.reveal")}
        onClick={() => {
          setFailed(false);
          void revealInSystem(root, path).catch(() => { setFailed(true); });
        }}>
        <FolderOpen aria-hidden />
      </Button>
      {failed && <span role="alert" className="text-xs text-destructive">{t("files.errors.revealFailed")}</span>}
    </>
  );
}
