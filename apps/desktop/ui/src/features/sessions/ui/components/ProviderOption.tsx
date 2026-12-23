import { useId, type Ref } from "react";
import { useTranslation } from "react-i18next";
import type { ProviderView } from "@/bindings";
import { CliCompatibilityNote, ProviderIcon } from "@/features/providers";
import { Label } from "@/shared/ui/atoms/label";
import { RadioGroupItem } from "@/shared/ui/atoms/radio-group";

/** One provider of the New session dialog: its radio (off unless available), version or why not. */
export function ProviderOption({ provider, radioRef }: { provider: ProviderView; radioRef: Ref<HTMLButtonElement> | null }) {
  const { t } = useTranslation();
  const id = useId();
  const detailId = useId();
  const compatibilityId = useId();
  const { status, cliCompatibility } = provider;
  const untested = cliCompatibility.state === "untested";
  const detail =
    status.state === "available"
      ? status.version
      : status.state === "notInstalled"
        ? t("sessions.dialog.notInstalled")
        : t("sessions.dialog.unresponsive");

  return (
    <div className="flex items-center gap-3">
      <RadioGroupItem
        ref={radioRef}
        id={id}
        value={provider.kind}
        disabled={status.state !== "available"}
        aria-describedby={untested ? `${detailId} ${compatibilityId}` : detailId}
      />
      <Label htmlFor={id} className="gap-1.5">
        <ProviderIcon provider={provider.kind} />
        {t(`providers.names.${provider.kind}`)}
      </Label>
      <span id={detailId} className="truncate text-xs text-muted-foreground">
        {detail}
      </span>
      <CliCompatibilityNote compatibility={cliCompatibility} id={compatibilityId} />
    </div>
  );
}
