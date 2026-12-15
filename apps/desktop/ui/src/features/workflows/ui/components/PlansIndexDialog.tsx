import { FileText, SquareTerminal } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import type { PlanView_Serialize } from "@/bindings";
import { openFile } from "@/features/files";
import { showSession } from "@/features/agents";
import { currentWorkContext, useWorktreesStore } from "@/features/projects";
import { sessionLocationOf, useSessionLocationStore, useSessionsStore, useSidebarOrder } from "@/features/sessions";
import { useReturnFocus } from "@/shared/hooks/useReturnFocus";
import { i18n } from "@/shared/i18n";
import { joinPath } from "@/shared/lib/paths";
import { KeyHint, useShortcutHandler } from "@/shared/shortcuts";
import { showToast } from "@/shared/state/toasts";
import { Dialog, DialogContent } from "@/shared/ui/atoms/dialog";
import { DialogTitleBar } from "@/shared/ui/molecules/dialog-title-bar";
import { planDocuments, usePlansIndexStore } from "@/features/workflows/ui/stores/plansIndexStore";
import { sessionWorkingOn, type PlanSessionCandidate } from "@/features/workflows/domain/plans";
import { LIST_PART } from "../../domain/longLists";
import { useShownPart } from "../hooks/useShownPart";
import { CutNote } from "./CutNote";
import { ShowMoreButton } from "./ShowMoreButton";
import { TaskProgress } from "./TaskProgress";
import { WorkflowErrorNotice } from "./WorkflowErrorNotice";

/**
 * Plans index (`Ctrl+Shift+L`): every plan of the active session's repository and its worktrees, with
 * its progress. Selecting one jumps to the session working on it, else opens its documents as panes.
 * Mount once, at the app's root. Closing without a choice gives the focus back to where it was (the
 * terminal, usually); a choice gives it to the session or the plan.
 */
export function PlansIndexDialog() {
  const { t } = useTranslation();
  const isOpen = usePlansIndexStore((s) => s.isOpen);
  const hide = usePlansIndexStore((s) => s.hide);
  const returnFocus = useReturnFocus(isOpen);

  useShortcutHandler("plans.index", () => {
    void usePlansIndexStore.getState().toggle(currentWorkContext()?.cwd ?? null);
  });

  return (
    <Dialog
      open={isOpen}
      onOpenChange={(open) => {
        if (!open) hide();
      }}
    >
      <DialogContent
        position="top"
        onCloseAutoFocus={returnFocus.onCloseAutoFocus}
        className="max-h-[76vh] w-[36rem] max-w-[92vw]"
      >
        <DialogTitleBar
          title={t("workflows.plans.title")}
          aside={<KeyHint shortcut="plans.index" />}
          description={t("workflows.plans.description")}
          closeLabel={t("workflows.plans.close")}
        />
        <DialogBoundary hasTitle>
          <PlansBody onChosen={returnFocus.forget} />
        </DialogBoundary>
      </DialogContent>
    </Dialog>
  );
}

/**
 * Opens a plan's documents in panes, the plan last so it is the one shown, with the keyboard. With too
 * many to open at once, the first ones, and it says so.
 */
async function openPlanDocuments(plan: PlanView_Serialize): Promise<void> {
  const root = plan.worktreePath;
  const { paths, isCut } = await planDocuments(plan);
  const [first, ...others] = paths;
  if (isCut) showToast(i18n.t("workflows.plans.documentsCut", { plan: plan.ticket ?? plan.label }), "warning");
  await Promise.all([
    ...others.map((path) => openFile(root, joinPath(root, path))),
    openFile(root, joinPath(root, first ?? plan.path), { focus: true }),
  ]);
}

/** The open sessions as the plans index matches them: sidebar order, where each works now. */
function useSessionCandidates(): PlanSessionCandidate[] {
  const ordered = useSidebarOrder();
  const locations = useSessionLocationStore((s) => s.locations);
  return useMemo(
    () =>
      ordered.map((session) => ({
        id: session.id,
        name: session.name ?? null,
        status: session.status,
        location: sessionLocationOf(session, locations[session.id]),
      })),
    [ordered, locations],
  );
}

/** Every known working tree: the listed plans' and each project's. */
function useKnownWorktrees(plans: readonly PlanView_Serialize[]): string[] {
  const byProject = useWorktreesStore((s) => s.byProject);
  return useMemo(
    () => [
      ...new Set([
        ...plans.map((plan) => plan.worktreePath),
        ...Object.values(byProject).flatMap((worktrees) => worktrees.map((w) => w.path)),
      ]),
    ],
    [plans, byProject],
  );
}

function PlansBody({ onChosen }: { onChosen: () => void }) {
  const { t } = useTranslation();
  const root = usePlansIndexStore((s) => s.root);
  const status = usePlansIndexStore((s) => s.status);
  const plans = usePlansIndexStore((s) => s.plans);
  const isCut = usePlansIndexStore((s) => s.isCut);
  const error = usePlansIndexStore((s) => s.error);
  const show = usePlansIndexStore((s) => s.show);
  const hide = usePlansIndexStore((s) => s.hide);

  const choose = (plan: PlanView_Serialize, session: PlanSessionCandidate | null) => {
    onChosen();
    hide();
    if (session) showSession(session.id);
    else void openPlanDocuments(plan);
  };

  if (root === null) return <p className="text-xs text-muted-foreground">{t("workflows.plans.noProject")}</p>;
  if (status === "loading") return <p className="text-xs text-muted-foreground">{t("workflows.plans.loading")}</p>;
  if (status === "error" && error !== null) {
    return <WorkflowErrorNotice error={error} onRetry={() => void show(root)} />;
  }
  if (plans.length === 0 && !isCut) {
    return <p className="text-xs text-muted-foreground">{t("workflows.plans.empty")}</p>;
  }

  return (
    <>
      {isCut && <CutNote>{t("workflows.plans.cut")}</CutNote>}
      {plans.length === 0 ? (
        <p className="text-xs text-muted-foreground">{t("workflows.cut.nothing")}</p>
      ) : (
        <PlanList plans={plans} onChoose={choose} />
      )}
    </>
  );
}

interface PlanListProps {
  plans: readonly PlanView_Serialize[];
  onChoose: (plan: PlanView_Serialize, session: PlanSessionCandidate | null) => void;
}

/** The plans, each with the session working on it; only the first part of a long index until the user asks for more. */
function PlanList({ plans, onChoose }: PlanListProps) {
  const { t } = useTranslation();
  const sessions = useSessionCandidates();
  const activeId = useSessionsStore((s) => s.activeId);
  const worktrees = useKnownWorktrees(plans);
  const { limit, showMore } = useShownPart(LIST_PART);

  return (
    <ul aria-label={t("workflows.plans.listLabel")} className="flex min-h-0 flex-col gap-2 overflow-y-auto">
      {plans.slice(0, limit).map((plan) => {
        const session = sessionWorkingOn(plan, sessions, worktrees, activeId);
        return (
          <PlanItem
            key={`${plan.worktreePath}:${plan.path}`}
            plan={plan}
            session={session}
            onSelect={() => {
              onChoose(plan, session);
            }}
          />
        );
      })}
      {plans.length > limit && (
        <li>
          <ShowMoreButton what="plans" hidden={plans.length - limit} onShowMore={showMore} />
        </li>
      )}
    </ul>
  );
}

interface PlanItemProps {
  plan: PlanView_Serialize;
  /** The live session working on it; `null`: selecting it opens its documents. */
  session: PlanSessionCandidate | null;
  onSelect: () => void;
}

/** One plan: the whole row selects it (a stretched button, so the current task's links stay links). */
function PlanItem({ plan, session, onSelect }: PlanItemProps) {
  const { t } = useTranslation();
  const name = plan.ticket ?? plan.label;
  const action =
    session === null
      ? t("workflows.plans.openDocuments", { plan: name })
      : session.name === null
        ? t("workflows.plans.goToItsSession", { plan: name })
        : t("workflows.plans.goToSession", { plan: name, session: session.name });
  const Icon = session === null ? FileText : SquareTerminal;
  return (
    <li className="relative flex flex-col gap-1 rounded-md border border-border px-3 py-2 hover:bg-accent has-[button:focus-visible]:ring-2 has-[button:focus-visible]:ring-ring">
      <div className="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-xs">
        <button
          type="button"
          aria-label={action}
          title={action}
          onClick={onSelect}
          className="flex items-center gap-1.5 text-left outline-none after:absolute after:inset-0 after:rounded-md after:content-['']"
        >
          <Icon aria-hidden className="size-3.5 shrink-0 text-muted-foreground" />
          <strong className="text-sm font-semibold">{name}</strong>
        </button>
        <span className="text-muted-foreground">{plan.branch ?? t("workflows.plans.detached")}</span>
        {plan.isMainWorktree && (
          <span className="rounded bg-muted px-1 text-muted-foreground">{t("workflows.plans.mainCheckout")}</span>
        )}
        {!plan.owned && (
          <span className="rounded bg-muted px-1 text-muted-foreground">{t("workflows.plans.inherited")}</span>
        )}
      </div>
      <TaskProgress progress={plan.progress} />
      <code className="truncate font-mono text-[0.7rem] text-muted-foreground" title={plan.worktreePath}>
        {plan.path}
      </code>
    </li>
  );
}
