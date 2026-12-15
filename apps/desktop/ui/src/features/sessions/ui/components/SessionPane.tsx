import type { DockviewPanelApi, IDockviewPanelProps } from "dockview-react";
import { RotateCcw } from "lucide-react";
import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import type { SessionStatusView } from "@/bindings";
import { useProjectsStore } from "@/features/projects";
import { sessionEndText } from "@/features/session-status";
import { Button } from "@/shared/ui/atoms/button";
import { TerminalView } from "@/features/terminals";
import type { SessionView } from "../../domain/types";
import { restartSession } from "../actions/sessionActions";
import { useSessionLabel } from "../hooks/useSessionLabel";
import { useSessionsStore } from "../stores/sessionsStore";

/** Over an ended session's terminal: why it ended, and Restart (same pane, same xterm). */
function SessionEndedNotice({ sessionId, status }: { sessionId: string; status: SessionStatusView }) {
  const { t } = useTranslation();
  const text = sessionEndText(t, status);
  if (text === null) return null;
  const failed = status.state === "failed";

  return (
    <div
      role={failed ? "alert" : "status"}
      className="absolute right-4 bottom-4 flex max-w-[calc(100%-2rem)] items-center gap-3 rounded-md border border-border bg-card px-3 py-2 text-xs text-card-foreground shadow-lg data-[failed=true]:border-destructive/50"
      data-failed={failed}
    >
      <span className="min-w-0 break-words">{text}</span>
      <Button
        size="xs"
        onClick={() => {
          void restartSession(sessionId);
        }}
      >
        <RotateCcw aria-hidden />
        {t("sessions.ended.restart")}
      </Button>
    </div>
  );
}

function SessionTerminal({ session, panel }: { session: SessionView; panel: DockviewPanelApi }) {
  const label = useSessionLabel(session);
  // The pane (a dockview group, role "region") and its header tab are named after the panel's title.
  useEffect(() => {
    panel.setTitle(label);
  }, [panel, label]);
  const visible = useProjectsStore((s) => s.activeProjectId === session.projectId);
  const focused = useSessionsStore((s) => s.activeId === session.id);
  // Only the active session's pane follows the focus requests: activating one re-renders no other.
  const focusRequest = useSessionsStore((s) => (s.activeId === session.id ? s.focusRequest : 0));

  return (
    <div data-session-pane={session.id} className="relative h-full w-full bg-background">
      <TerminalView
        terminalKey={session.id}
        visible={visible}
        focused={focused}
        focusRequest={focusRequest}
        overlay={<SessionEndedNotice sessionId={session.id} status={session.status} />}
      />
    </div>
  );
}

/**
 * A pane showing a session: its terminal, visible while its project's grid is on screen. The panel's
 * id is the session's id.
 */
export function SessionPane({ api }: IDockviewPanelProps) {
  const session = useSessionsStore((s) => s.sessions.find((x) => x.id === api.id));
  return session ? <SessionTerminal session={session} panel={api} /> : null;
}
