import { SessionFiles } from "@/features/files";
import { useTranslation } from "react-i18next";
import type { ReactNode } from "react";
import { PartBoundary } from "@/features/layout";
import type { WorkContext } from "@/features/projects";
import { SectionHeading } from "@/shared/ui/atoms/section-heading";
import { PanelStatus, WatchOffNote } from "@/shared/ui/molecules/panel-status";
import { useArtifactsStore } from "@/features/workflows/ui/stores/artifactsStore";
import { locationKey } from "../../domain/progress";
import { CutNote } from "./CutNote";
import { DetectedNote } from "./DetectedNote";
import { DocumentList } from "./DocumentList";
import { FeaturePicker } from "./FeaturePicker";
import { SetUpPrompt } from "./SetUpPrompt";
import { TaskLists } from "./TaskLists";
import { TaskProgress } from "./TaskProgress";
import { TicketHeader } from "./TicketHeader";
import { TicketPicker } from "./TicketPicker";
import { useArtifactsEvents } from "../hooks/useArtifactsEvents";
import { useArtifactsWatch } from "../hooks/useArtifactsWatch";
import { WorkflowErrorNotice } from "./WorkflowErrorNotice";

/**
 * Artifacts tab: the workflow of the work context (the selector in its header; Auto: where the active
 * session works, its folder and branch; else the active project's root) — ticket, progress, tasks and documents — kept live while mounted.
 */
export function ArtifactsPanel({ context, contextSelector }: { context: WorkContext | null; contextSelector?: ReactNode }) {
  const { t } = useTranslation();
  const root = context?.cwd ?? null;
  useArtifactsEvents();
  useArtifactsWatch(root, context?.branch ?? null, context?.sessionName ?? null, context?.sessionId ?? null);

  return (
    <section aria-label={t("workflows.panel.label")} className="flex min-h-0 flex-col gap-3 text-sm">
      <div className="flex justify-end empty:hidden">{contextSelector}</div>
      {context?.sessionId && <SessionFiles id={context.sessionId} root={context.cwd} />}
      {context === null ? (
        <PanelStatus state="empty">{t("workflows.panel.noProject")}</PanelStatus>
      ) : (
        <ContainedBody projectId={context.projectId} />
      )}
    </section>
  );
}

/** The body, drawn again when what it shows changes; the panel outside keeps following the files. */
function ContainedBody({ projectId }: { projectId: string }) {
  const workflow = useArtifactsStore((s) => s.workflow);
  const artifacts = useArtifactsStore((s) => s.artifacts);
  const taskLists = useArtifactsStore((s) => s.taskLists);
  return (
    <PartBoundary part="part" resetKeys={[workflow, artifacts, taskLists]}>
      <PanelBody projectId={projectId} />
    </PartBoundary>
  );
}

function PanelBody({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const status = useArtifactsStore((s) => s.status);
  const workflow = useArtifactsStore((s) => s.workflow);
  const artifacts = useArtifactsStore((s) => s.artifacts);
  const isCut = useArtifactsStore((s) => s.isCut);
  const firstProgress = useArtifactsStore((s) => s.taskLists[0]?.progress);
  // Another place starts from the first part of its lists again.
  const place = useArtifactsStore((s) => locationKey({ root: s.root ?? "", ...s.scope }));
  const error = useArtifactsStore((s) => s.error);
  const watchFailed = useArtifactsStore((s) => s.watchFailed);
  const refresh = useArtifactsStore((s) => s.refresh);

  return (
    <>
      {(status === "idle" || status === "loading") && (
        <PanelStatus state="loading">{t("workflows.panel.loading")}</PanelStatus>
      )}
      {status === "error" && error !== null && (
        <WorkflowErrorNotice error={error} onRetry={() => void refresh()} />
      )}
      {status === "noProfile" && <SetUpPrompt projectId={projectId} />}
      {status === "ready" && workflow !== null && (
        <>
          <TicketHeader workflow={workflow} />
          <TicketPicker />
          <FeaturePicker />
          {workflow.source === "detected" && workflow.preset && (
            <DetectedNote projectId={projectId} preset={workflow.preset} />
          )}
          {isCut && <CutNote>{t("workflows.cut.files")}</CutNote>}
          {firstProgress && <TaskProgress progress={firstProgress} />}
          <div className="flex flex-col gap-2">
            <SectionHeading tone="green">{t("workflows.tasks.title")}</SectionHeading>
            <TaskLists key={place} />
          </div>
          <div className="flex flex-col gap-2">
            <SectionHeading tone="teal">{t("workflows.docs.title")}</SectionHeading>
            <DocumentList key={place} artifacts={artifacts.filter((a) => a.kind === "doc")} />
          </div>
        </>
      )}
      {watchFailed && (
        <WatchOffNote retry={{ label: t("common.retry"), onRetry: () => void refresh() }}>
          {t("workflows.panel.watchFailed")}
        </WatchOffNote>
      )}
    </>
  );
}
