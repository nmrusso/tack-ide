import { useTranslation } from "react-i18next";
import type { ReviewPreview } from "@/features/reviews/domain/types";
import { Notice } from "@/shared/ui/molecules/notice";

/** How many references are listed; the rest are counted. */
const SHOWN_REFERENCES = 8;

function Codes({ items }: { items: readonly string[] }) {
  return items.map((item) => (
    <li key={item}>
      <code className="rounded bg-muted px-1 font-mono break-all">{item}</code>
    </li>
  ));
}

/**
 * What the text quoted in a review holds that the user may not expect: words the agent may read as
 * files, characters that do not show. It informs; nothing is blocked (an import is a reference too).
 */
export function ReviewWarnings({ warnings }: { warnings: ReviewPreview["warnings"] }) {
  const { t } = useTranslation();
  const { pathReferences, invisibleCharacters } = warnings;
  const more = pathReferences.length - SHOWN_REFERENCES;
  return (
    <>
      {pathReferences.length > 0 && (
        <Notice role="note" title={t("reviews.send.warnings.pathsTitle")}>
          <p>{t("reviews.send.warnings.pathsBody")}</p>
          <ul className="flex flex-wrap gap-1">
            <Codes items={pathReferences.slice(0, SHOWN_REFERENCES)} />
            {more > 0 && <li className="text-muted-foreground">{t("reviews.send.warnings.more", { count: more })}</li>}
          </ul>
        </Notice>
      )}
      {invisibleCharacters.length > 0 && (
        <Notice role="note" title={t("reviews.send.warnings.invisibleTitle")}>
          <p>{t("reviews.send.warnings.invisibleBody")}</p>
          <ul className="flex flex-wrap gap-1">
            <Codes items={invisibleCharacters} />
          </ul>
        </Notice>
      )}
    </>
  );
}
