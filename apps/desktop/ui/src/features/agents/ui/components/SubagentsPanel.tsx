import { useCallback, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { PartBoundary } from "@/features/layout";
import { selectedRunOf, useAgentsStore, useSessionAgents } from "@/features/agents/ui/stores/agentsStore";
import { openFile } from "@/features/files";
import type { WorkContext } from "@/features/projects";
import { sessionLocationOf, useSessionLocationStore, useSessionsStore } from "@/features/sessions";
import { AgentTree } from "./AgentTree";
import type { RequestNotice } from "./requestNotice";
import { SubagentView } from "./SubagentView";

interface RequestSlot {
  /** Shows the request of one that waits for the user. */
  RequestNotice?: RequestNotice | undefined;
}

/**
 * The right panel's Subagents tab (R17): the active session's subagents as a tree; the selected one
 * (from here, the sidebar or the palette) shows its live, read-only view, and the work context on
 * Auto follows its worktree. Follows the work context's session (`context`, the workbench's: the
 * active one); switching sessions closes the view.
 */
export function SubagentsPanel({ context, RequestNotice }: RequestSlot & { context: WorkContext | null }) {
  const { t } = useTranslation();
  const sessionId = context?.sessionId ?? null;
  if (sessionId === null) {
    return <p className="p-2 text-sm text-muted-foreground">{t("agents.panel.noSession")}</p>;
  }
  return <ContainedSubagents key={sessionId} sessionId={sessionId} RequestNotice={RequestNotice} />;
}

/** The session's subagents, drawn again when they change. */
function ContainedSubagents({ sessionId, RequestNotice }: RequestSlot & { sessionId: string }) {
  const runs = useSessionAgents(sessionId);
  return (
    <PartBoundary part="part" resetKeys={[runs]}>
      <SessionSubagentsPanel sessionId={sessionId} RequestNotice={RequestNotice} />
    </PartBoundary>
  );
}

function SessionSubagentsPanel({ sessionId, RequestNotice }: RequestSlot & { sessionId: string }) {
  const { t } = useTranslation();
  const runs = useSessionAgents(sessionId);
  const loadState = useAgentsStore((s) => s.loadStates[sessionId]);
  const selected = useAgentsStore((s) => selectedRunOf(s, sessionId));
  const select = useAgentsStore((s) => s.select);
  const session = useSessionsStore((s) => s.sessions.find((x) => x.id === sessionId));
  const location = useSessionLocationStore((s) => s.locations[sessionId]);
  // Links in its messages resolve where it works; while that is unknown they open nothing.
  const root = selected?.activeWorktree ?? (session ? sessionLocationOf(session, location) : null);
  const onOpenFile = useCallback(
    (path: string) => {
      if (root !== null) void openFile(root, path, { focus: true });
    },
    [root],
  );

  useEffect(() => {
    useAgentsStore.getState().ensureLoaded(sessionId);
  }, [sessionId]);

  if (selected) {
    return (
      <SubagentView
        key={selected.id}
        run={selected}
        root={root ?? ""}
        onOpenFile={onOpenFile}
        RequestNotice={RequestNotice}
        onClose={() => {
          select(sessionId, null);
        }}
      />
    );
  }
  if (runs.length === 0) {
    return (
      <p role={loadState === "failed" ? "alert" : undefined} className="p-2 text-sm text-muted-foreground">
        {loadState === "failed" ? t("agents.panel.loadFailed") : t("agents.panel.empty")}
      </p>
    );
  }
  return (
    <AgentTree
      runs={runs}
      RequestNotice={RequestNotice}
      onSelect={(agentId) => {
        select(sessionId, agentId);
      }}
    />
  );
}
