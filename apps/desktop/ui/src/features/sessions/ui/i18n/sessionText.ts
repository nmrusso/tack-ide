import type { TFunction } from "i18next";
import type { SessionStatusView } from "@/bindings";
import { launchFailureText, sessionStatusLabel, type SubagentsActivity } from "@/features/session-status";
import { SESSION_NAME_MAX } from "../../domain/sessionName";
import type { SessionErrorKind, SessionView } from "../../domain/types";

/**
 * The session's name (the backend always gives one: the user's or "Claude 1"-style); a session an
 * older app saved without one shows its provider.
 */
export function sessionLabel(t: TFunction, session: Pick<SessionView, "name" | "provider">): string {
  return session.name ?? t(`providers.names.${session.provider}`);
}

/** A session's status in words; `subagents`: what its subagents do, which can show while its main agent does nothing. */
export function sessionStatusText(t: TFunction, status: SessionStatusView, subagents: SubagentsActivity = "none"): string {
  switch (status.state) {
    case "starting":
      return t("sessions.status.starting");
    case "running":
      return subagents === "none" ? t("sessions.status.running") : sessionStatusLabel(t, status, subagents);
    case "exited":
      return t("sessions.status.exited", { code: status.code });
    case "failed":
      return t("sessions.status.failed", { reason: launchFailureText(t, status.failure) });
    case "interrupted":
      return t("sessions.status.interrupted");
    case "working":
    case "waiting":
    case "idle":
      return sessionStatusLabel(t, status, subagents);
  }
}

/** `path`: what the backend's message is for the kinds about a folder (`worktreesFolderLinked`, `worktreeOutsideProject`). */
export function sessionErrorText(t: TFunction, kind: SessionErrorKind, path = ""): string {
  return t(`sessions.errors.${kind}`, { max: SESSION_NAME_MAX, path });
}
