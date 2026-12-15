import { TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { CliCompatibilityView } from "@/bindings";
import { Notice } from "@/shared/ui/molecules/notice";

/**
 * Inline mark next to a provider whose CLI version is outside the tested range (the New session
 * dialog). Informative only: the provider can still start sessions. Nothing for a tested or
 * undetected version. `id`: for the provider's `aria-describedby`.
 */
export function CliCompatibilityNote({ compatibility, id }: { compatibility: CliCompatibilityView; id?: string }) {
  const { t } = useTranslation();
  if (compatibility.state !== "untested") return null;
  return (
    <Notice layout="inline" tone="warning" icon={TriangleAlert} id={id} className="shrink-0">
      {t("providers.cli.untested", { range: compatibility.testedRange })}
    </Notice>
  );
}
