import { useTranslation } from "react-i18next";
import { cn } from "@/shared/lib/utils";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { BLOCK } from "./detailBlock";

/** A request's whole tool input, as it was sent. */
export function InputView({ json }: { json: string }) {
  const { t } = useTranslation();
  return (
    <pre aria-label={t("inbox.detail.input")} className={cn(BLOCK, "whitespace-pre-wrap break-all")}>
      <VisibleText>{json}</VisibleText>
    </pre>
  );
}
