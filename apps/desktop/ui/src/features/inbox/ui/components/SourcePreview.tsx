import { useTranslation } from "react-i18next";
import { cn } from "@/shared/lib/utils";
import { Button } from "@/shared/ui/atoms/button";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { useInPlaceToggle } from "../hooks/useInPlaceToggle";
import { BLOCK } from "./detailBlock";

/** How many lines show before the user asks for all of them. */
const PREVIEW_LINES = 200;

/** Text to be written, with line numbers: its first lines, and all of them on request. */
export function SourcePreview({ label, content }: { label: string; content: string }) {
  const { t } = useTranslation();
  const [all, toggle] = useInPlaceToggle();
  const lines = content.split("\n");
  const hidden = all ? 0 : Math.max(0, lines.length - PREVIEW_LINES);
  return (
    <>
      <div role="figure" aria-label={label} className={cn(BLOCK, "py-1")}>
        {lines.slice(0, lines.length - hidden).map((line, index) => (
          <div key={index} className="flex gap-3 whitespace-pre-wrap break-all">
            <span aria-hidden className="w-6 shrink-0 text-right text-muted-foreground select-none">
              {index + 1}
            </span>
            <span>
              <VisibleText>{line}</VisibleText>
            </span>
          </div>
        ))}
        {hidden > 0 && <p className="pt-1 text-muted-foreground">{t("inbox.detail.moreLines", { count: hidden })}</p>}
      </div>
      {lines.length > PREVIEW_LINES && (
        <Button type="button" variant="link" size="xs" aria-expanded={all} onClick={toggle} className="h-auto self-start px-0">
          {all ? t("inbox.detail.showLess") : t("inbox.detail.showAll", { count: lines.length })}
        </Button>
      )}
    </>
  );
}
