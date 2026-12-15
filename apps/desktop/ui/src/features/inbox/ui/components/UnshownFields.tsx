import type { TFunction } from "i18next";
import { useTranslation } from "react-i18next";
import type { PendingRequest } from "@/features/inbox/domain/types";
import { unshownFieldsOf, type PlainField } from "@/features/inbox/domain/unshownFields";
import { Button } from "@/shared/ui/atoms/button";
import { VisibleText } from "@/shared/ui/atoms/visible-text";
import { Notice } from "@/shared/ui/molecules/notice";
import { useInPlaceToggle } from "../hooks/useInPlaceToggle";
import { InputView } from "./InputView";

function plainText(t: TFunction, language: string, { name, value }: PlainField): string {
  switch (name) {
    case "timeout": {
      const seconds = new Intl.NumberFormat(language, { style: "unit", unit: "second", maximumFractionDigits: 3 });
      return t("inbox.unshown.timeout", { time: seconds.format(value / 1_000) });
    }
    case "offset":
      return t("inbox.unshown.offset", { line: value });
    case "limit":
      return t("inbox.unshown.limit", { count: value });
  }
}

/** The common harmless fields an answer approves too, as plain details (nothing when there is none). */
export function PlainFields({ request }: { request: PendingRequest }) {
  const { t, i18n } = useTranslation();
  const { plain } = unshownFieldsOf(request);
  if (plain.length === 0) return null;
  return (
    <p className="flex flex-wrap gap-x-3 text-xs text-muted-foreground">
      {plain.map((field) => (
        <span key={field.name}>{plainText(t, i18n.language, field)}</span>
      ))}
    </p>
  );
}

/**
 * What the detail leaves out of what an answer approves: common harmless fields as plain details,
 * any other one named in a notice, and the full input, which opens in place.
 */
export function UnshownFields({ request }: { request: PendingRequest }) {
  const { t } = useTranslation();
  const [open, toggle] = useInPlaceToggle();
  if (request.unshownFields.length === 0) return null;
  const { unknown } = unshownFieldsOf(request);
  return (
    <div className="flex flex-col gap-1">
      <PlainFields request={request} />
      {unknown.length > 0 && (
        <Notice role="note" tone="warning" title={t("inbox.unshown.title")}>
          <p>{t("inbox.unshown.body")}</p>
          <ul className="flex flex-wrap gap-1">
            {unknown.map((path) => (
              <li key={path}>
                <code className="rounded bg-muted px-1 font-mono break-all">
                  <VisibleText>{path}</VisibleText>
                </code>
              </li>
            ))}
          </ul>
        </Notice>
      )}
      <Button type="button" variant="link" size="xs" aria-expanded={open} onClick={toggle} className="h-auto self-start px-0">
        {open ? t("inbox.unshown.hideInput") : t("inbox.unshown.showInput")}
      </Button>
      {open && <InputView json={request.toolInputJson} />}
    </div>
  );
}
