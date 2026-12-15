import { Ticket } from "lucide-react";
import { useTranslation } from "react-i18next";
import { LabeledSelect } from "@/shared/ui/molecules/labeled-select";
import { useArtifactsStore } from "@/features/workflows/ui/stores/artifactsStore";

/**
 * The ticket the artifacts resolve with when the branch names no ticket folder and it changed
 * several (most recently modified first): Auto (the latest) or one picked. Only with two or more
 * candidates, or while one is picked.
 */
export function TicketPicker() {
  const { t } = useTranslation();
  const workflow = useArtifactsStore((s) => s.workflow);
  const picked = useArtifactsStore((s) => s.pickedTicket);
  const pickTicket = useArtifactsStore((s) => s.pickTicket);

  const candidates = workflow?.ticketCandidates ?? [];
  if (candidates.length < 2 && picked === null) return null;
  // What detection picks: the ticket in use while nothing is picked, else the latest candidate.
  const auto = picked === null ? (workflow?.ticket?.id ?? null) : (candidates[0] ?? null);

  return (
    <LabeledSelect
      icon={Ticket}
      label={t("workflows.ticket.picker")}
      title={t("workflows.ticket.pickerHint")}
      value={picked}
      unsetLabel={auto === null ? t("workflows.ticket.autoNone") : t("workflows.ticket.auto", { id: auto })}
      options={candidates}
      onValueChange={(id) => {
        void pickTicket(id);
      }}
    />
  );
}
