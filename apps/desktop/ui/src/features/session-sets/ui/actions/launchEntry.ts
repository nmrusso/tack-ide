import type { SessionStatusView } from "@/bindings";
import {
  restoreSession,
  sessionErrorText,
  startSessionFresh,
  toSessionErrorKind,
  useSessionsStore,
  type SessionView,
} from "@/features/sessions";
import type { SessionSetEntryRestore } from "@/features/session-sets/domain/types";
import { printTerminalNotice } from "@/features/terminals";
import { i18n } from "@/shared/i18n";
import { showToast } from "@/shared/state/toasts";

/**
 * Launching what a restore brought back, one session at a time: resumed in its conversation, else
 * started fresh, with what the user should know about it. Shared by the sets and by the sessions saved
 * for later.
 */

/** How long after resuming an ended CLI (with an error) means the conversation could not resume. */
export const RESUME_GRACE_MS = 15_000;

type NoticeKind = "fresh" | "resumeFailed" | "cwdMissing" | "failed";

/** What did not come back as it was saved. */
export interface EntryNotice {
  kind: NoticeKind;
  name: string;
  reason?: string;
}

const t = i18n.t.bind(i18n);

export function noticeText({ kind, name, reason = "" }: EntryNotice): string {
  return t(`sessionSets.restore.notices.${kind}`, { name, reason });
}

/** The CLI ended with an error (or could not start): a resume that did this did not resume. */
function resumeBroke(status: SessionStatusView): boolean {
  return status.state === "failed" || (status.state === "exited" && status.code !== 0);
}

/** Starts an entry's session fresh; says so in its terminal. `null` when it started, else why not. */
async function startFresh(
  sessionId: string,
  noticeKey: "sessionSets.terminal.fresh" | "sessionSets.terminal.resumeFailed",
): Promise<string | null> {
  try {
    await startSessionFresh(sessionId);
  } catch (error) {
    return sessionErrorText(t, toSessionErrorKind(error));
  }
  printTerminalNotice(sessionId, t(noticeKey));
  return null;
}

/** How a resume went: the session stayed (`held`), its CLI ended with an error (`broke`), or it was closed (`gone`). */
type ResumeOutcome = "held" | "broke" | "gone";

/**
 * Watches a resumed session until it is known how the resume went: when its CLI ends with an error
 * (the conversation is gone), when `isBack` says it is there, or after `RESUME_GRACE_MS`. Later
 * endings are the user's business.
 */
function watchResume(sessionId: string, isBack: (session: SessionView) => boolean): Promise<ResumeOutcome> {
  const deadline = Date.now() + RESUME_GRACE_MS;
  return new Promise((resolve) => {
    const outcome = (): ResumeOutcome | null => {
      const session = useSessionsStore.getState().sessions.find((s) => s.id === sessionId);
      if (session === undefined) return "gone";
      if (Date.now() > deadline) return "held";
      if (resumeBroke(session.status)) return "broke";
      return isBack(session) ? "held" : null;
    };
    const check = () => {
      const known = outcome();
      if (known === null) return;
      clearTimeout(timer);
      unsubscribe();
      resolve(known);
    };
    const unsubscribe = useSessionsStore.subscribe(check);
    // Stops listening once the grace period is over, even if nothing changes.
    const timer = setTimeout(check, RESUME_GRACE_MS + 1);
    check();
  });
}

/** How a launch is followed once its CLI was resumed. */
interface LaunchOptions {
  /** Tells a resumed session that is there for sure before the grace period is over. */
  isBack: (session: SessionView) => boolean;
  /** A resume that failed after `launchEntry` answered. */
  onLateNotice: (notice: EntryNotice) => void;
}

const DEFAULT_OPTIONS: LaunchOptions = {
  isBack: () => false,
  onLateNotice: (notice) => {
    showToast(noticeText(notice), "warning");
  },
};

/**
 * Follows a resumed session (`watchResume`); one that did not resume starts fresh, with a notice.
 * Resolves to whether the conversation came back.
 */
async function followResume(sessionId: string, name: string, { isBack, onLateNotice }: LaunchOptions): Promise<boolean> {
  const outcome = await watchResume(sessionId, isBack);
  if (outcome !== "broke") return outcome === "held";
  const failed = await startFresh(sessionId, "sessionSets.terminal.resumeFailed");
  onLateNotice(failed ? { kind: "failed", name, reason: failed } : { kind: "resumeFailed", name });
  return false;
}

/** How launching an entry went. */
export interface EntryLaunch {
  /** Its CLI was started (resumed or fresh). */
  launched: boolean;
  /** Whether the session came back as saved, once that is known (a resume takes a while to tell). */
  back: Promise<boolean>;
}

const NOT_BACK = Promise.resolve(false);

/**
 * Launches one restored entry; adds what the user should know to `notices` (a resume that fails later
 * says it through `onLateNotice`: by default, in a toast of its own).
 */
export async function launchEntry(
  entry: SessionSetEntryRestore,
  name: string,
  notices: EntryNotice[],
  options: LaunchOptions = DEFAULT_OPTIONS,
): Promise<EntryLaunch> {
  if (entry.result === "failed") {
    notices.push({ kind: "failed", name, reason: sessionErrorText(t, entry.error) });
    return { launched: false, back: NOT_BACK };
  }
  const { sessionId } = entry;
  let launched = true;
  let back: Promise<boolean> = NOT_BACK;
  if (entry.result === "resume") {
    let resumed = false;
    try {
      const restored = await restoreSession(sessionId);
      resumed = !resumeBroke(restored.status);
    } catch (error) {
      console.warn("cannot resume a saved session", error);
    }
    if (resumed) {
      back = followResume(sessionId, name, options);
    } else {
      const failed = await startFresh(sessionId, "sessionSets.terminal.resumeFailed");
      notices.push(failed ? { kind: "failed", name, reason: failed } : { kind: "resumeFailed", name });
      launched = failed === null;
    }
  } else {
    const failed = await startFresh(sessionId, "sessionSets.terminal.fresh");
    notices.push(failed ? { kind: "failed", name, reason: failed } : { kind: "fresh", name });
    launched = failed === null;
    back = Promise.resolve(launched);
  }
  if (entry.cwdMissing) {
    notices.push({ kind: "cwdMissing", name });
    printTerminalNotice(sessionId, t("sessionSets.terminal.cwdMissing", { folder: entry.cwd }));
  }
  return { launched, back };
}
