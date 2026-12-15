import { ShieldAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { SessionView } from "../../domain/types";
import { LabeledIcon } from "@/shared/ui/atoms/labeled-icon";

/**
 * A red shield on a session launched in a dangerous mode (Claude bypass permissions, Codex without
 * sandbox or approvals); its tooltip says what that means. Nothing for any other session.
 */
export function DangerousFlag({ session }: { session: SessionView }) {
  const { t } = useTranslation();
  if (!session.dangerous) return null;
  return (
    <LabeledIcon
      label={t("sessions.dangerous.label")}
      title={t("sessions.dangerous.tooltip")}
      tone="danger"
      data-dangerous=""
    >
      <ShieldAlert aria-hidden className="size-3.5" />
    </LabeledIcon>
  );
}
