import { ChevronLeft, ChevronRight } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import type { ImagePosition } from "../../domain/documentList";
import type { SessionDocument } from "../../domain/types";

interface ImageStepsProps {
  name: string;
  position: ImagePosition;
  onStep: (to: SessionDocument | null) => void;
}

/** Previous and next image of the session, and which one this is; at an end its button stays, doing nothing, with the keyboard. */
export function ImageSteps({ name, position, onStep }: ImageStepsProps) {
  const { t } = useTranslation();
  const previousLabel = t("documents.pane.previousImage");
  const nextLabel = t("documents.pane.nextImage");
  const previousTitle = useShortcutTitle(previousLabel, "document.previousImage");
  const nextTitle = useShortcutTitle(nextLabel, "document.nextImage");
  const end = "aria-disabled:cursor-default aria-disabled:opacity-50";
  return (
    <span className="flex shrink-0 items-center gap-1">
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={previousLabel}
        title={previousTitle}
        aria-disabled={position.previous === null}
        className={end}
        onClick={() => {
          onStep(position.previous);
        }}
      >
        <ChevronLeft aria-hidden />
      </Button>
      <span role="status" className="whitespace-nowrap tabular-nums">
        <span className="sr-only">{name}, </span>
        {t("documents.pane.position", { position: position.position, count: position.count })}
      </span>
      <Button
        variant="ghost"
        size="icon-xs"
        aria-label={nextLabel}
        title={nextTitle}
        aria-disabled={position.next === null}
        className={end}
        onClick={() => {
          onStep(position.next);
        }}
      >
        <ChevronRight aria-hidden />
      </Button>
    </span>
  );
}
