import type { ReactNode } from "react";
import { SubagentsPanel } from "@/features/agents";
import { SkillsPanel } from "@/features/catalog";
import { ChangesPanel } from "@/features/changes";
import { DocumentsPanel, NewDocumentsCount } from "@/features/documents";
import { SubagentRequestNotice } from "@/features/inbox";
import { PartBoundary } from "@/features/layout";
import type { WorkContext } from "@/features/projects";
import { PullRequestsPanel } from "@/features/pulls";
import { useSessionsStore } from "@/features/sessions";
import { ArtifactsPanel } from "@/features/workflows";
import { useActiveContext } from "../stores/activeContext";
import { CHANGES_SLOTS } from "./changesSlots";
import { WorkContextSelector } from "./WorkContextSelector";

/* The right panel's tabs (`rightPanelTabs.tsx`), each handed the work context the workbench computes. */

/** A tab's panel for the work context; one that cannot be drawn leaves the other tabs, and is drawn again for another context. */
function ContextPanel({ children }: { children: (context: WorkContext | null) => ReactNode }) {
  const context = useActiveContext();
  return (
    <PartBoundary part="panel" resetKeys={[context?.key]}>
      {children(context)}
    </PartBoundary>
  );
}

/** Changes, for the work context, with the context selector in its header and the review bar. */
export function ChangesTab() {
  return (
    <ContextPanel>
      {(context) => (
        <ChangesPanel context={context} contextSelector={<WorkContextSelector context={context} />} slots={CHANGES_SLOTS} />
      )}
    </ContextPanel>
  );
}

/** The pull requests of the work context's project: its sessions' and subagents'. */
export function PullRequestsTab() {
  return <ContextPanel>{(context) => <PullRequestsPanel context={context} />}</ContextPanel>;
}

/** Subagents, of the work context's session, with the requests of the ones that wait. */
export function SubagentsTab() {
  return <ContextPanel>{(context) => <SubagentsPanel context={context} RequestNotice={SubagentRequestNotice} />}</ContextPanel>;
}

/** Artifacts, for the work context, with the context selector in its header. */
export function ArtifactsTab() {
  return (
    <ContextPanel>
      {(context) => <ArtifactsPanel context={context} contextSelector={<WorkContextSelector context={context} />} />}
    </ContextPanel>
  );
}

/** The documents of the work context's session, wherever they are; the ones under its own folder open in the editor. */
export function DocumentsTab() {
  return <ContextPanel>{(context) => <SessionDocumentsPanel sessionId={context?.sessionId ?? null} />}</ContextPanel>;
}

function SessionDocumentsPanel({ sessionId }: { sessionId: string | null }) {
  const root = useSessionsStore((s) => {
    const session = s.sessions.find((other) => other.id === sessionId);
    return session ? (session.activeWorktree ?? session.cwd) : null;
  });
  return <DocumentsPanel session={sessionId !== null && root !== null ? { id: sessionId, root } : null} />;
}

/** How many new documents the active session has, on the tab. */
export function DocumentsTabCount() {
  return <NewDocumentsCount sessionId={useSessionsStore((s) => s.activeId)} />;
}

/** Skills, where the work context is. */
export function SkillsTab() {
  return <ContextPanel>{(context) => <SkillsPanel context={context} />}</ContextPanel>;
}
