import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { MarkdownLabels } from "@/shared/ui/organisms/markdown";

/** The Markdown view's own texts in the UI language (stable until the language changes). */
export function useMarkdownLabels(): MarkdownLabels {
  const { t } = useTranslation();
  return useMemo(
    () => ({
      externalLink: (href) => t("files.markdown.externalLink", { href }),
      image: (alt) => t("files.markdown.image", { alt }),
      imageUnavailable: (src) => t("files.markdown.imageUnavailable", { src }),
      overLimit: t("common.plainText.overLimit"),
      failed: t("common.plainText.failed"),
    }),
    [t],
  );
}
