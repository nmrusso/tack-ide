import { SquareTerminal } from "lucide-react";
import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { MarkdownContent, openFile } from "@/features/files";
import type { PendingRequest } from "@/features/inbox/domain/types";
import { keyOf } from "@/features/inbox/domain/requests";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { Button } from "@/shared/ui/atoms/button";
import { parentOf } from "@/shared/lib/paths";
import { usePlanFeedbackFocus } from "../hooks/planFeedbackFocus";

interface PlanReviewProps {
  request: PendingRequest;
  plan: string;
  planFilePath: string | null;
  disabled: boolean;
  onSendBack: (feedback: string) => void;
  /** "Go to terminal": goes to the request's session. */
  onGoTo: (request: PendingRequest) => void;
}

/**
 * An `ExitPlanMode` request: the plan rendered, the reminder that Claude only takes an approval in
 * the terminal ("Go to terminal"), and the feedback that sends it back to keep planning (the inbox's
 * deny key puts the keyboard there, `focusPlanFeedback`).
 */
export function PlanReview({ request, plan, planFilePath, disabled, onSendBack, onGoTo }: PlanReviewProps) {
  const { t } = useTranslation();
  const key = keyOf(request);
  const feedback = useInboxStore((s) => s.denyMessages[key] ?? "");
  const root = request.cwd ?? (planFilePath ? parentOf(planFilePath) : "/");
  const documentPath = planFilePath ?? `${root}/PLAN.md`;
  const ready = feedback.trim() !== "" && !disabled;
  const feedbackRef = useRef<HTMLTextAreaElement>(null);
  usePlanFeedbackFocus(key, feedbackRef);

  return (
    <div className="flex flex-col gap-2">
      <div className="max-h-80 overflow-auto rounded-md border border-border bg-muted/20 px-3 py-2 text-sm">
        <MarkdownContent
          source={plan}
          documentPath={documentPath}
          root={root}
          onOpenFile={(path) => {
            useInboxStore.getState().close();
            void openFile(root, path, { focus: true });
          }}
        />
      </div>
      <div className="flex items-center gap-2 rounded-md bg-warning/10 px-2 py-1.5 text-xs text-warning">
        <p className="flex-1">{t("inbox.plan.terminalOnly")}</p>
        <Button
          type="button"
          variant="outline"
          size="xs"
          onClick={() => {
            onGoTo(request);
          }}
        >
          <SquareTerminal aria-hidden />
          {t("inbox.plan.goToTerminal")}
        </Button>
      </div>
      <form
        className="flex items-start gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          if (ready) onSendBack(feedback.trim());
        }}
      >
        <textarea
          ref={feedbackRef}
          aria-label={t("inbox.plan.feedbackLabel")}
          placeholder={t("inbox.plan.feedbackPlaceholder")}
          value={feedback}
          rows={2}
          onChange={(event) => {
            useInboxStore.getState().setDenyMessage(key, event.target.value);
          }}
          className="min-h-12 flex-1 resize-y rounded-md border border-input bg-transparent px-2 py-1 text-xs outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 dark:bg-input/30"
        />
        <Button type="submit" variant="outline" size="xs" disabled={!ready}>
          {t("inbox.plan.sendBack")}
        </Button>
      </form>
    </div>
  );
}
