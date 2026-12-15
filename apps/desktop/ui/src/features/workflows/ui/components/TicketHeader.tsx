import { ExternalLink as ExternalLinkIcon, GitBranch } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { SessionWorkflowView_Serialize } from "@/bindings";
import { openExternal } from "@/shared/adapters/opener";
import { ExternalLink } from "@/shared/ui/molecules/external-link";

interface TicketHeaderProps {
  workflow: SessionWorkflowView_Serialize;
}

/** The ticket derived from the branch (a link when the profile has a `url`), the branch and the profile. */
export function TicketHeader({ workflow }: TicketHeaderProps) {
  const { t } = useTranslation();
  const { ticket, branch, profile } = workflow;

  return (
    <header className="flex flex-col gap-1">
      {ticket === null ? (
        <p className="text-sm text-muted-foreground">{t("workflows.ticket.none")}</p>
      ) : (
        <div role="group" aria-label={t("workflows.ticket.label")} className="text-sm font-semibold">
          {ticket.url === null ? (
            <span>{ticket.id}</span>
          ) : (
            <ExternalLink
              href={ticket.url}
              onOpen={openExternal}
              label={t("workflows.ticket.open", { id: ticket.id })}
              className="inline-flex items-center gap-1"
            >
              {ticket.id}
              <ExternalLinkIcon aria-hidden className="size-3" />
            </ExternalLink>
          )}
        </div>
      )}
      <div className="flex flex-wrap items-center gap-x-3 gap-y-0.5 text-xs text-muted-foreground">
        <span className="inline-flex items-center gap-1">
          <GitBranch aria-hidden className="size-3" />
          {branch === null ? t("workflows.ticket.branchUnknown") : t("workflows.ticket.branch", { branch })}
        </span>
        {profile !== null && <span>{t("workflows.ticket.profile", { name: profile.name })}</span>}
      </div>
    </header>
  );
}
