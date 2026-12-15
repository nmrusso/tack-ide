import { useTranslation } from "react-i18next";
import type { HostAvailability } from "@/features/pulls/domain/types";
import { openExternal } from "@/shared/adapters/opener";
import { ExternalLink } from "@/shared/ui/molecules/external-link";

const GH_INSTALL_URL = "https://cli.github.com";
const GH_LOGIN = "gh auth login";

/** Why GitHub cannot be asked, and the one command (or page) that fixes it. */
export function AvailabilityHint({ availability }: { availability: Exclude<HostAvailability, "ok"> }) {
  const { t } = useTranslation();
  return (
    <p role="note" className="text-muted-foreground">
      {availability === "ghMissing" && (
        <>
          {t("pulls.availability.ghMissing")}{" "}
          <ExternalLink href={GH_INSTALL_URL} onOpen={openExternal} className="text-foreground underline">
            {t("pulls.availability.ghMissingLink")}
          </ExternalLink>
        </>
      )}
      {availability === "notAuthenticated" && (
        <>
          {t("pulls.availability.notAuthenticatedBefore")}{" "}
          <code className="rounded-sm bg-muted px-1 font-mono text-foreground">{GH_LOGIN}</code>{" "}
          {t("pulls.availability.notAuthenticatedAfter")}
        </>
      )}
      {availability === "unsupportedRemote" && t("pulls.availability.unsupportedRemote")}
    </p>
  );
}
