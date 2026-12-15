import type { TFunction } from "i18next";
import type { LaunchFailureView, SessionStatusView } from "@/bindings";

/**
 * How a session looks: `pending` (starting, or running without saying what it does), `working`,
 * `background` (its main agent is not working, a subagent is), `waiting` (needs the user), `idle`,
 * `ended` (exited cleanly) or `error` (failed, or exited with a non-zero code).
 */
export type SessionStatusTone = "pending" | "working" | "background" | "waiting" | "idle" | "ended" | "error";

/** What a session's subagents do, taken together: one waits for the user, else one works, else nothing. */
export type SubagentsActivity = "waiting" | "working" | "none";

/**
 * How a session looks wherever it is drawn: its own status (its main agent's) and what its subagents
 * do. One that waits for the user makes the session wait, whatever the main agent does; one that works
 * shows only while the main agent does not. A session that starts, ended or failed has none to count.
 */
export function sessionStatusTone(status: SessionStatusView, subagents: SubagentsActivity = "none"): SessionStatusTone {
  const own = ownTone(status);
  if (status.state === "starting" || own === "waiting" || own === "ended" || own === "error") return own;
  if (subagents === "waiting") return "waiting";
  return subagents === "working" && own !== "working" ? "background" : own;
}

function ownTone(status: SessionStatusView): Exclude<SessionStatusTone, "background"> {
  switch (status.state) {
    case "starting":
    case "running":
      return "pending";
    case "working":
      return "working";
    case "waiting":
      return "waiting";
    case "idle":
      return "idle";
    case "exited":
      return status.code === 0 ? "ended" : "error";
    case "failed":
      return "error";
    case "interrupted":
      return "ended";
  }
}

/** The translated label of a session's look (`"Waiting for your permission"`, `"A subagent waits for you"`…). */
export function sessionStatusLabel(t: TFunction, status: SessionStatusView, subagents: SubagentsActivity = "none"): string {
  const tone = sessionStatusTone(status, subagents);
  if (tone === "background") return t("sessionStatus.state.background");
  if (tone === "waiting" && status.state !== "waiting") return t("sessionStatus.state.waiting.subagent");
  switch (status.state) {
    case "starting":
      return t("sessionStatus.state.starting");
    case "running":
      return t("sessionStatus.state.running");
    case "working":
      return t("sessionStatus.state.working");
    case "waiting":
      return t(`sessionStatus.state.waiting.${status.reason}`);
    case "idle":
      return t("sessionStatus.state.idle");
    case "exited":
      return t("sessionStatus.state.exited", { code: status.code });
    case "failed":
      return t("sessionStatus.state.failed", { reason: launchFailureText(t, status.failure) });
    case "interrupted":
      return t("sessionStatus.state.interrupted");
  }
}

/**
 * Why a session's CLI could not start, in the user's language (completes "Failed: …"). The
 * backend's technical detail of a spawn failure (English) is not shown.
 */
export function launchFailureText(t: TFunction, failure: LaunchFailureView): string {
  switch (failure.kind) {
    case "cwdMissing":
      return t("sessionStatus.failure.cwdMissing", { path: failure.path });
    case "providerNotInstalled":
      return t("sessionStatus.failure.providerNotInstalled", {
        provider: t(`providers.names.${failure.provider}`),
      });
    case "spawnFailed":
      return t("sessionStatus.failure.spawnFailed");
  }
}

/** Why a session ended (its terminal notice and pane overlay), `null` while it runs. */
export function sessionEndText(t: TFunction, status: SessionStatusView): string | null {
  if (status.state === "exited") return t("sessions.ended.exited", { code: status.code });
  if (status.state === "failed") return t("sessions.ended.failed", { reason: launchFailureText(t, status.failure) });
  return null;
}
