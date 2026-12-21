import type { DockviewPanelApi, IDockviewPanelProps } from "dockview-react";
import { RotateCcw } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { SessionStatusView } from "@/bindings";
import { useProjectsStore } from "@/features/projects";
import { sessionEndText } from "@/features/session-status";
import { Button } from "@/shared/ui/atoms/button";
import { openFile, rememberFile, useSessionFiles } from "@/features/files";
import { localLink } from "@/shared/lib/localLink";
import { TerminalView, terminalScreen, previousTerminalItem } from "@/features/terminals";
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
  const { t } = useTranslation();
  const pane = useRef<HTMLDivElement>(null);
  const root = session.activeWorktree ?? session.cwd;
  const { id } = session;
  const [blocked, setBlocked] = useState(false);
  useEffect(() => {
    const element = pane.current;
    function open(event: Event) {
      const uri: unknown = (event as CustomEvent<unknown>).detail;
      if (typeof uri !== "string") return;
      const path = localLink(root, uri);
      setBlocked(!path);
      if (path) {
        rememberFile(id, path);
        void openFile(root, path, { focus: true });
      }
    }
    element?.addEventListener("terminal-file", open);
    return () => element?.removeEventListener("terminal-file", open);
  }, [id, root]);
  const label = useSessionLabel(session);
  // The pane (a dockview group, role "region") and its header tab are named after the panel's title.
  useEffect(() => {
    panel.setTitle(label);
  }, [panel, label]);
  const visible = useProjectsStore((s) => s.activeProjectId === session.projectId);
  const focused = useSessionsStore((s) => s.activeId === session.id);
  const codex = session.provider === "codex" && !!session.terminalId;
  useSessionFiles(id, root, codex && ((visible && focused) || session.status.state === "working"));
  // Only the active session's pane follows the focus requests: activating one re-renders no other.
  const focusRequest = useSessionsStore((s) => (s.activeId === session.id ? s.focusRequest : 0));

  return (
    <div ref={pane} data-session-pane={session.id} className="flex h-full w-full flex-col bg-background">
      {blocked && <button className="text-xs text-destructive" onClick={() => { setBlocked(false); }}>{t("sessions.localOnly")} ×</button>}
      <div className="relative min-h-0 flex-1">
      <TerminalView
        terminalKey={session.id}
        visible={visible}
        focused={focused}
        focusRequest={focusRequest}
        overlay={<SessionEndedNotice sessionId={session.id} status={session.status} />}
      />
      </div>
      {codex && visible && <CodexPrompt id={id} waiting={session.status.state === "waiting"} />}
    </div>
  );
}

const shortcut = "Shift + ←";

function CodexPrompt({ id, waiting }: { id: string; waiting: boolean }) {
  const { t } = useTranslation();
  const [prompt, setPrompt] = useState(false);
  useEffect(() => {
    const check = () => {
      const screen = terminalScreen(id);
      setPrompt(/would you like to (?:run|allow|proceed)|yes, proceed|shift\s*\+?\s*(?:←|left)|approval required|pending approval|awaiting approval|requires approval|waiting for (?:your )?input|aprobación pendiente|requiere aprobación|esperando tu respuesta/i.test(screen));
    };
    check();
    const timer = setInterval(check, 750);
    return () => { clearInterval(timer); };
  }, [id]);
  return (
    <div className="flex items-center justify-end gap-2 border-t px-2 text-xs text-muted-foreground">
      {(prompt || waiting) && <span role="status" className="rounded bg-accent px-2 py-1 font-medium text-accent-foreground">{t("sessions.checkPrompt")}</span>}
      <Button size="xs" variant="ghost" onClick={() => { previousTerminalItem(id); }}>
        {t("sessions.previousPrompt")} <kbd>{shortcut}</kbd>
      </Button>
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
