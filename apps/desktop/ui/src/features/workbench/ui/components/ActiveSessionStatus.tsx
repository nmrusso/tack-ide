import { FolderOpen, GitBranch, Pin } from "lucide-react";
import { useTranslation } from "react-i18next";
import { SessionActivityBadge, SubagentCounter } from "@/features/agents";
import { ProviderIcon } from "@/features/providers";
import { useSessionLabel, useSessionsStore, type SessionView } from "@/features/sessions";
import { useActiveContext } from "../stores/activeContext";
import { useLocationOrigin } from "../hooks/locationOrigin";

function SessionSummary({ session }: { session: SessionView }) {
  const { t } = useTranslation();
  const label = useSessionLabel(session);
  const context = useActiveContext();
  const cwd = context?.cwd ?? session.cwd;
  const branch = context?.branch ?? null;
  const pinned = context?.pinned ?? false;
  const origin = useLocationOrigin(context);
  return (
    <span className="flex min-w-0 items-center gap-3">
      <span
        className="flex min-w-0 items-center gap-1.5 text-foreground"
        aria-label={t("layout.statusBar.session", { provider: t(`providers.names.${session.provider}`), name: label })}
      >
        <ProviderIcon provider={session.provider} />
        <span aria-hidden className="truncate">
          {label}
        </span>
      </span>
      <SessionActivityBadge session={session} />
      <SubagentCounter sessionId={session.id} />
      {pinned && (
        <span role="img" aria-label={t("layout.statusBar.pinned")} title={t("layout.statusBar.pinned")} className="flex">
          <Pin aria-hidden className="size-3 shrink-0" />
        </span>
      )}
      {branch !== null && (
        <span className="flex min-w-0 items-center gap-1" aria-label={t("layout.statusBar.branch", { branch })}>
          <GitBranch aria-hidden className="size-3 shrink-0" />
          <span aria-hidden className="truncate">
            {branch}
          </span>
        </span>
      )}
      <span
        className="flex min-w-0 items-center gap-1"
        title={origin === null ? cwd : `${cwd}\n${origin}`}
        aria-label={t("layout.statusBar.cwd", { path: cwd })}
      >
        <FolderOpen aria-hidden className="size-3 shrink-0" />
        <span aria-hidden className="truncate font-mono">
          {cwd}
        </span>
      </span>
    </span>
  );
}

/**
 * The status bar's part about the active session (TECHNICAL.md §5): provider, name, status,
 * subagents, and the work context's branch and folder (a pin when the user pinned it); the folder's
 * tooltip says what placed the session there and when. `null` without an active session.
 */
export function ActiveSessionStatus() {
  const session = useSessionsStore((s) => s.sessions.find((x) => x.id === s.activeId));
  return session ? <SessionSummary session={session} /> : null;
}
