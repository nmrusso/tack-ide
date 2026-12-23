import { useTranslation } from "react-i18next";
import type { ImageViewLabels } from "@/shared/ui/molecules/image-view";

/** The image view's own texts in the UI language. */
export function useImageLabels(): ImageViewLabels {
  const { t } = useTranslation();
  return {
    fit: t("files.image.fit"),
    actual: t("files.image.actual"),
    failed: t("files.image.failed"),
    tooLarge: (size) => t("files.image.tooLarge", { ...size }),
  };
}
