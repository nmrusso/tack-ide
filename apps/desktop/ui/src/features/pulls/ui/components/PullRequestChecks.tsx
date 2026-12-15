import { ChevronDown, ChevronRight } from "lucide-react";
import { useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { PullRequestCheck, PullRequestStatus } from "@/features/pulls/domain/types";
import { openExternal } from "@/shared/adapters/opener";
import { useNow } from "@/shared/hooks/useNow";
import { formatDuration } from "@/shared/lib/format";
import { cn } from "@/shared/lib/utils";
import { SectionHeading } from "@/shared/ui/atoms/section-heading";
import { ExternalLink } from "@/shared/ui/molecules/external-link";
import { checkDuration, checksSummaryText, sortChecks } from "../../domain/describePullRequest";
import { CheckIcon } from "./PullRequestIcons";

function CheckRow({ check, now }: { check: PullRequestCheck; now: number }) {
  const { t, i18n } = useTranslation();
  const duration = checkDuration(check, now);
  const state = t(`pulls.checks.states.${check.state}`);
  return (
    <li
      data-state={check.state}
      title={check.conclusion ? `${state} (${check.conclusion})` : state}
      className={cn("flex min-w-0 items-center gap-1.5 px-1 py-px", check.state === "skipped" && "opacity-60")}
    >
      <CheckIcon state={check.state} />
      {check.url !== null ? (
        <ExternalLink href={check.url} onOpen={openExternal} className="min-w-0 flex-1 truncate text-foreground">
          {check.name}
        </ExternalLink>
      ) : (
        <span className="min-w-0 flex-1 truncate">{check.name}</span>
      )}
      {duration !== null && (
        <span className="shrink-0 text-muted-foreground tabular-nums">{formatDuration(duration, i18n.language)}</span>
      )}
    </li>
  );
}

/**
 * Each check with a stable React key: a matrix repeats a name (its URL tells the runs apart), and a
 * repeat of both gets its occurrence number, so a row keeps its key when the order changes.
 */
function keyedChecks(checks: readonly PullRequestCheck[]): { key: string; check: PullRequestCheck }[] {
  const seen = new Map<string, number>();
  return checks.map((check) => {
    const base = `${check.name}\n${check.url ?? ""}`;
    const repeat = seen.get(base) ?? 0;
    seen.set(base, repeat + 1);
    return { key: repeat === 0 ? base : `${base}\n${String(repeat)}`, check };
  });
}

function CheckList({ id, label, checks }: { id?: string; label: string; checks: readonly PullRequestCheck[] }) {
  const now = useNow(1_000);
  return (
    <ul id={id} aria-label={label} data-zebra="" className="flex flex-col">
      {keyedChecks(sortChecks(checks)).map(({ key, check }) => (
        <CheckRow key={key} check={check} now={now} />
      ))}
    </ul>
  );
}

/**
 * The checks of a pull request: one line with how many of each, the failing ones (with how long they
 * took, and a link to their run) always under it, and the others when it is opened.
 */
export function PullRequestChecks({ status }: { status: PullRequestStatus }) {
  const { t, i18n } = useTranslation();
  const [open, setOpen] = useState(false);
  const othersId = useId();
  const failing = status.checks.filter((check) => check.state === "failing");
  const others = status.checks.filter((check) => check.state !== "failing");
  if (status.checks.length === 0) return <p className="text-muted-foreground">{t("pulls.checks.none")}</p>;

  const summary = t("pulls.checks.heading", { summary: checksSummaryText(t, i18n.language, status.checksSummary) });
  const Chevron = open ? ChevronDown : ChevronRight;
  return (
    <div className="flex flex-col gap-1">
      <SectionHeading tone="violet" className="font-medium tracking-normal normal-case">
        {others.length === 0 ? (
          summary
        ) : (
          <button
            type="button"
            aria-expanded={open}
            aria-controls={open ? othersId : undefined}
            onClick={() => {
              setOpen(!open);
            }}
            className="flex min-w-0 flex-1 items-center gap-1 rounded-sm text-left outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
          >
            <Chevron aria-hidden className="size-3 shrink-0" />
            {summary}
          </button>
        )}
      </SectionHeading>
      {failing.length > 0 && <CheckList label={t("pulls.checks.failingLabel")} checks={failing} />}
      {open && <CheckList id={othersId} label={t("pulls.checks.othersLabel")} checks={others} />}
    </div>
  );
}
