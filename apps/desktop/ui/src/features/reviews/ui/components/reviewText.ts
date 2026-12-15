import type { TFunction } from "i18next";
import type { SendBlock } from "@/features/reviews/domain/reviewComments";
import type { DiffSide, ReviewTarget } from "@/features/reviews/domain/types";

/** Where a comment is: `src/a.ts:12–14`, `(before the change)` on the old side. */
export function locationText(
  t: TFunction,
  { file, side, startLine, endLine }: { file: string; side: DiffSide; startLine: number; endLine: number },
): string {
  const lines =
    startLine === endLine
      ? t("reviews.lines.one", { line: startLine })
      : t("reviews.lines.range", { from: startLine, to: endLine });
  const location = t("reviews.lines.location", { file, lines });
  return side === "old" ? t("reviews.lines.oldSide", { location }) : location;
}

/** A subagent as the user knows it: its type and description, else whatever of it is known. */
function agentText(
  t: TFunction,
  agent: { agentId: string; agentType: string | null; description: string | null },
): string {
  if (agent.agentType && agent.description) {
    return t("reviews.target.agent", { type: agent.agentType, description: agent.description });
  }
  return agent.description ?? agent.agentType ?? agent.agentId;
}

/** Who the review is about: "To Claude 1", or "About subagent Explore “…”, via Claude 1". */
export function targetText(t: TFunction, target: ReviewTarget, session: string): string {
  if (target.kind === "session") return t("reviews.target.session", { session });
  return t("reviews.target.subagent", { agent: agentText(t, target), session });
}

export function sendBlockText(t: TFunction, block: SendBlock): string {
  return t(`reviews.blocked.${block}`);
}
