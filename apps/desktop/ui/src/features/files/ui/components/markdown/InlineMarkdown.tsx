import { memo } from "react";
import { useTranslation } from "react-i18next";
import { openExternal } from "@/shared/adapters/opener";
import { InlineMarkdown as InlineMarkdownView } from "@/shared/ui/molecules/inline-markdown";
import { useMarkdownLabels } from "../../hooks/useMarkdownLabels";

const openInBrowser = (href: string) => {
  void openExternal(href);
};

/** One line of Markdown (a task's label): http/https links open in the browser. */
export const InlineMarkdown = memo(function InlineMarkdown({ text }: { text: string }) {
  const { t } = useTranslation();
  const { externalLink } = useMarkdownLabels();
  return (
    <InlineMarkdownView text={text} onOpenLink={openInBrowser} linkTitle={externalLink} plainMark={t("common.plainText.mark")} />
  );
});
