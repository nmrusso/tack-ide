import { TriangleAlert } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { ProviderView } from "@/bindings";
import { undismissedClis, type UntestedCli } from "../../domain/untestedClis";
import { useCliNoticeStore } from "../stores/cliNoticeStore";
import { Button } from "@/shared/ui/atoms/button";
import { Popover, PopoverContent, PopoverTrigger } from "@/shared/ui/atoms/popover";

interface UntestedCliIndicatorProps {
  /** The providers as last detected (`null` before the first detection). */
  providers: readonly ProviderView[] | null;
  /** The details closed (the keyboard goes back to the terminal). */
  onClosed?: () => void;
}

/**
 * Status-bar warning while a detected Claude/Codex CLI version is outside the tested range and the
 * user has not dismissed it: a tooltip names the versions, a click opens the details, where each one
 * can be dismissed for good (per provider and version; a newer untested version warns again).
 */
export function UntestedCliIndicator({ providers, onClosed }: UntestedCliIndicatorProps) {
  const { t } = useTranslation();
  const titleId = useId();
  const dismissed = useCliNoticeStore((s) => s.dismissed);
  const clis = undismissedClis(providers, dismissed);
  if (clis.length === 0) return null;

  const name = (cli: UntestedCli) => t(`providers.names.${cli.provider}`);
  const tooltip = clis
    .map((cli) => t("providers.cli.tooltip", { provider: name(cli), version: cli.version, range: cli.testedRange }))
    .join("\n");

  return (
    <Popover
      onOpenChange={(open) => {
        if (!open) onClosed?.();
      }}
    >
      <PopoverTrigger asChild>
        <Button
          size="icon-xs"
          variant="ghost"
          aria-label={t("providers.cli.indicator")}
          title={tooltip}
          className="text-warning"
        >
          <TriangleAlert aria-hidden />
        </Button>
      </PopoverTrigger>
      <PopoverContent
        side="top"
        align="end"
        aria-labelledby={titleId}
        className="grid gap-2 text-xs"
        onCloseAutoFocus={(event) => {
          // `onClosed` decides where the keyboard goes, not the trigger.
          if (onClosed) event.preventDefault();
        }}
      >
        <strong id={titleId} className="text-sm font-semibold">
          {t("providers.cli.indicator")}
        </strong>
        <p className="text-muted-foreground">{t("providers.cli.body")}</p>
        <ul className="grid gap-1.5">
          {clis.map((cli) => (
            <li key={`${cli.provider}-${cli.version}`} className="flex items-center justify-between gap-2">
              <span className="min-w-0 truncate">
                {t("providers.cli.item", { provider: name(cli), version: cli.version, range: cli.testedRange })}
              </span>
              <Button
                size="xs"
                variant="outline"
                aria-label={t("providers.cli.dismissNamed", { provider: name(cli), version: cli.version })}
                onClick={() => {
                  useCliNoticeStore.getState().dismiss(cli);
                  onClosed?.();
                }}
              >
                {t("providers.cli.dismiss")}
              </Button>
            </li>
          ))}
        </ul>
      </PopoverContent>
    </Popover>
  );
}
