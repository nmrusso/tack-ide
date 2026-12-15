import { FileUp } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { Button } from "@/shared/ui/atoms/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/shared/ui/atoms/dialog";

interface ExportToRepoButtonProps {
  /** Where the file goes (`.tack/workflow.toml` of the repository). */
  path: string;
  disabled: boolean;
  /** Why it is disabled, if it is. */
  disabledReason: string | null;
  onExport: () => void;
}

/** "Export to repo": asks first, since the file is versioned with the code and then wins. */
export function ExportToRepoButton({ path, disabled, disabledReason, onExport }: ExportToRepoButtonProps) {
  const { t } = useTranslation();
  const [confirming, setConfirming] = useState(false);

  return (
    <>
      <Button
        type="button"
        variant="outline"
        disabled={disabled}
        title={disabledReason ?? t("workflows.setup.actions.exportHint", { path })}
        onClick={() => {
          setConfirming(true);
        }}
      >
        <FileUp aria-hidden />
        {t("workflows.setup.actions.export")}
      </Button>
      <Dialog open={confirming} onOpenChange={setConfirming}>
        <DialogContent className="sm:max-w-md">
          <DialogBoundary>
            <DialogHeader>
              <DialogTitle>{t("workflows.setup.exportConfirm.title")}</DialogTitle>
              <DialogDescription className="break-words">
                {t("workflows.setup.exportConfirm.body", { path })}
              </DialogDescription>
            </DialogHeader>
            <DialogFooter>
              <Button
                type="button"
                variant="ghost"
                onClick={() => {
                  setConfirming(false);
                }}
              >
                {t("workflows.setup.exportConfirm.cancel")}
              </Button>
              <Button
                type="button"
                onClick={() => {
                  setConfirming(false);
                  onExport();
                }}
              >
                {t("workflows.setup.exportConfirm.confirm")}
              </Button>
            </DialogFooter>
          </DialogBoundary>
        </DialogContent>
      </Dialog>
    </>
  );
}
