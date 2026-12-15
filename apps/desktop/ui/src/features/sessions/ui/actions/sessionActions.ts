import type { ProviderKindView, SessionStatusView } from "@/bindings";
import { isPaneShown } from "@/features/layout";
import { useProjectsStore } from "@/features/projects";
import { loadProviders } from "@/features/providers";
import { sessionEndText } from "@/features/session-status";
import {
  connectTerminal,
  disposeTerminal,
  prepareTerminal,
  printTerminalNotice,
  receivesOutput,
  restartTerminal,
  setTerminalInput,
} from "@/features/terminals";
import { toUiError } from "@/shared/adapters/commandError";
import { i18n } from "@/shared/i18n";
import { announceSessionClosed } from "@/shared/lib/sessionClosed";
import { isDialogOpen } from "@/shared/state/overlays";
import * as restoreApi from "../../adapters/restoreApi";
import * as api from "../../adapters/sessionsApi";
import { terminalInputFor } from "../../domain/input";
import { baseLaunchOptions } from "../../domain/launchOptions";
import { validateSessionName } from "../../domain/sessionName";
import type { LaunchOptions, RestoredSession, SessionChange, SessionErrorKind, SessionRefusal, SessionView } from "../../domain/types";
import { sessionErrorText } from "../i18n/sessionText";
import { useSessionLocationStore } from "../stores/sessionLocationStore";
import { announceSessionMoved } from "../stores/sessionMoves";
import { findSession, useSessionsStore } from "../stores/sessionsStore";
import { useSessionsUiStore } from "../stores/sessionsUiStore";
import { activateSession, focusActiveSession } from "./workContextActions";

/**
 * Session use cases on the UI side: each one talks to the backend, then keeps the sessions store and
 * the terminal pool (one xterm per session id) in step. Backend `session-changed` events go through
 * `handleSessionChange`, so changes made elsewhere (closing a project closes its sessions) show too.
 */

const store = () => useSessionsStore.getState();

const toSessionRefusal = (error: unknown): SessionRefusal =>
  toUiError(api.isSessionCommandError, error, "sessions: the action");

export function toSessionErrorKind(error: unknown): SessionErrorKind {
  return toSessionRefusal(error).kind;
}

const errorText = (kind: SessionErrorKind): string => sessionErrorText(i18n.t, kind);

/** The terminal follows the status: input gate, and a notice when the CLI ends. */
function followStatus(sessionId: string, status: SessionStatusView, previous: SessionStatusView | null) {
  setTerminalInput(sessionId, terminalInputFor(status));
  if (previous?.state === status.state) return;
  const notice = sessionEndText(i18n.t, status);
  if (notice) printTerminalNotice(sessionId, notice);
}

function applyStatus(sessionId: string, status: SessionStatusView): void {
  const previous = findSession(sessionId)?.status;
  if (!previous) return;
  store().setStatus(sessionId, status);
  followStatus(sessionId, status, previous);
}

function addSession(session: SessionView): void {
  const previous = findSession(session.id)?.status ?? null;
  store().upsert(session);
  followStatus(session.id, session.status, previous);
}

/** A shown session's CLI runs in `terminalId` now (e.g. after a restart): input and resizes go there. */
function followTerminal(sessionId: string, terminalId: string | null | undefined): void {
  if (terminalId && findSession(sessionId)) connectTerminal(sessionId, terminalId);
}

/**
 * A session is gone: its tab and its xterm; every store that keeps something per session (its
 * remembered file tree too) hears it through the shared session-closed hook.
 */
function forgetSession(sessionId: string): void {
  const known = findSession(sessionId) !== undefined;
  store().remove(sessionId, useProjectsStore.getState().projects);
  disposeTerminal(sessionId);
  if (known) announceSessionClosed(sessionId);
}

const isGone = (kind: SessionErrorKind) => kind === "notFound" || kind === "sessionClosed";

/** Applies one backend change. */
export function handleSessionChange(change: SessionChange): void {
  switch (change.change) {
    case "created":
      // The create call's answer may have come first: it is at least as recent.
      if (!findSession(change.session.id)) addSession(change.session);
      return;
    case "renamed":
      store().setName(change.sessionId, change.name);
      return;
    case "statusChanged":
      applyStatus(change.sessionId, change.status);
      followTerminal(change.sessionId, change.terminalId);
      return;
    case "closed":
    case "suspended":
      // Suspended: its project closed; the next launch offers it for restore.
      forgetSession(change.sessionId);
      return;
    case "locationChanged":
      // Listeners (the panels following the session) still read where it was.
      announceSessionMoved(change.sessionId, change.cwd);
      useSessionLocationStore.getState().set(change.sessionId, {
        cwd: change.cwd,
        branch: change.branch,
        source: change.source,
        since: change.since,
      });
      return;
    case "workContextChanged":
      store().setWorktrees(change.sessionId, change.worktreePath, change.workWorktree ?? null);
      return;
    case "providerSessionBound":
      store().setProviderSessionId(change.sessionId, change.providerSessionId);
      return;
    case "resync":
      void resyncSessions();
      return;
  }
}

/** Starts whose session may be listed already, its output on its way to the terminal they prepared. */
const starting = new Set<Promise<unknown>>();

/** `start`, known to be under way until it settles. */
async function whileStarting<T>(start: Promise<T>): Promise<T> {
  starting.add(start);
  try {
    return await start;
  } finally {
    starting.delete(start);
  }
}

/**
 * Loads the sessions the backend has open. Those running since before this page (it was reloaded)
 * come with their recent output, and go on from there.
 */
export async function loadSessions(): Promise<void> {
  let open: SessionView[];
  try {
    open = await api.listOpenSessions();
  } catch (error) {
    console.warn("cannot list the open sessions", error);
    return;
  }
  for (const session of open) {
    connectTerminal(session.id, api.terminalIdOf(session));
    addSession(session);
  }
  void attachOutputs(open);
}

/** Streams the running sessions of `open` whose output this page does not get yet to their terminals. */
async function attachOutputs(open: readonly SessionView[]): Promise<void> {
  // One that is only now starting gets its output already: attaching would take it away.
  if (starting.size > 0) await Promise.allSettled(starting);
  for (const { id, terminalId } of open) {
    const status = findSession(id)?.status;
    if (!status || !terminalId || receivesOutput(id)) continue;
    const sink = restartTerminal(id);
    api.attachSessionOutput(id, sink.write).catch((error: unknown) => {
      console.warn("cannot attach a session's output", error);
    });
    // Its size is sent again: the CLI draws its screen anew.
    connectTerminal(id, terminalId);
    setTerminalInput(id, terminalInputFor(status));
  }
}

/**
 * Some changes were lost on the way (`resync`): lists the open sessions again, takes their names,
 * statuses and terminals as they are now, drops the ones that are gone and reads again where each
 * one works.
 */
async function resyncSessions(): Promise<void> {
  // Only these can be gone: one created while the list is on its way is not in it yet.
  const known = store().sessions.map((s) => s.id);
  let open: SessionView[];
  try {
    open = await api.listOpenSessions();
  } catch (error) {
    console.warn("cannot list the open sessions", error);
    return;
  }
  const listed = new Set(open.map((s) => s.id));
  for (const id of known) if (!listed.has(id)) forgetSession(id);
  for (const session of open) {
    connectTerminal(session.id, api.terminalIdOf(session));
    addSession(session);
    void useSessionLocationStore.getState().refresh(session.id);
  }
}

/**
 * What a new session of `provider` in the project starts from in the dialog: the last options used
 * there (the backend remembers them), else the provider's defaults.
 */
export async function launchDefaults(projectId: string, provider: ProviderKindView): Promise<LaunchOptions> {
  try {
    const options = await api.defaultLaunchOptions(projectId, provider);
    if (options.provider === provider) return options;
  } catch (error) {
    console.warn("cannot read the last launch options", error);
  }
  return baseLaunchOptions(provider);
}

/**
 * The default name a new session of `provider` would get in the project now, to show in the dialog;
 * `null` when the backend cannot say (the session is named when it is created, as always).
 */
export async function suggestedSessionName(projectId: string, provider: ProviderKindView): Promise<string | null> {
  try {
    return await api.suggestSessionName(projectId, provider);
  } catch (error) {
    console.warn("cannot read the default session name", error);
    return null;
  }
}

/**
 * After a sidebar menu: the keyboard goes to the active terminal, unless a dialog took it (the
 * palette, the file finder, settings, a form, an inline rename: every one registers while open).
 */
export function focusAfterMenu(): void {
  if (!isDialogOpen()) focusActiveSession();
}

/**
 * Opens the new-session dialog, for `projectId` (its "+" or menu) or else the active project; it says
 * why a session was just refused there (`refusal`).
 */
export function openNewSessionDialog(projectId: string | null = null, refusal: SessionRefusal | null = null): void {
  if (useProjectsStore.getState().projects.length === 0) return;
  useSessionsUiStore.getState().setDialogOpen(true, projectId, refusal);
  void loadProviders();
}

/**
 * Starts a new session and shows it, its terminal focused. Without `launchOptions` it launches with
 * the project's last ones for that provider (the backend remembers them). Resolves to why the
 * backend refused, or `null` (a CLI that could not start still opens, as `failed`).
 */
export async function createSession(request: {
  projectId: string;
  provider: ProviderKindView;
  name: string | null;
  launchOptions?: LaunchOptions | null;
  /** Its own worktree (projects whose worktree mode is `ask` or `create`); absent: the backend decides. */
  worktree?: { create: boolean; name: string | null } | null;
}): Promise<SessionRefusal | null> {
  const name = request.name?.trim() ?? "";
  const pending = prepareTerminal();
  let session: SessionView;
  try {
    const start = api.createSession(
      {
        projectId: request.projectId,
        provider: request.provider,
        name: name || null,
        launchOptions: request.launchOptions ?? null,
        ...(request.worktree ? { worktree: request.worktree } : {}),
        cols: pending.cols,
        rows: pending.rows,
      },
      pending.write,
    );
    session = await whileStarting(start);
  } catch (error) {
    pending.discard();
    return toSessionRefusal(error);
  }
  pending.adopt(session.id, api.terminalIdOf(session));
  addSession(session);
  activateSession(session.id);
  return null;
}

/**
 * The restore dialog's `restore` in the workspace (integration of M2 with M1's terminal pool): resumes
 * a session of the previous run in its own xterm, as `createSession` does, so its output shows there
 * from the first byte.
 */
export async function restoreSession(sessionId: string): Promise<RestoredSession> {
  const pending = prepareTerminal();
  let restored: RestoredSession;
  try {
    const { cols, rows } = pending;
    restored = await whileStarting(restoreApi.restoreSession({ sessionId, cols, rows }, pending.write));
  } catch (error) {
    pending.discard();
    throw error;
  }
  pending.adopt(restored.id, api.terminalIdOf(restored));
  addSession(restored);
  return restored;
}

/**
 * The startup restore finished: restoring may reopen closed projects, so the open projects are read
 * again; then the first restored session shows in a pane with its terminal focused (its project
 * becomes the shown one).
 */
export async function showRestoredSessions(restored: readonly RestoredSession[]): Promise<void> {
  await useProjectsStore.getState().load();
  const first = restored[0];
  if (first) activateSession(first.id);
}

/**
 * Starts a session's CLI as a new conversation, in its xterm, without taking the keyboard: a session
 * a set brought back with nothing to resume, or whose resume failed. It need not be listed yet.
 * Rejects with a `SessionCommandError`.
 */
export async function startSessionFresh(sessionId: string): Promise<SessionView> {
  const restart = restartTerminal(sessionId);
  let restarted: SessionView;
  try {
    restarted = await api.restartSession({ sessionId, cols: restart.cols, rows: restart.rows }, restart.write);
  } catch (error) {
    const status = findSession(sessionId)?.status;
    if (status) setTerminalInput(sessionId, terminalInputFor(status));
    throw error;
  }
  restart.connect(api.terminalIdOf(restarted));
  addSession(restarted);
  return restarted;
}

/** Starts a session's CLI again in the same tab and xterm, and focuses it. */
export async function restartSession(sessionId: string): Promise<void> {
  const session = findSession(sessionId);
  if (!session) return;
  const restart = restartTerminal(sessionId);
  applyStatus(sessionId, { state: "starting" });
  activateSession(sessionId);
  try {
    const restarted = await api.restartSession(
      { sessionId, cols: restart.cols, rows: restart.rows },
      restart.write,
    );
    restart.connect(api.terminalIdOf(restarted));
    applyStatus(sessionId, restarted.status);
  } catch (error) {
    const kind = toSessionErrorKind(error);
    if (isGone(kind)) {
      forgetSession(sessionId);
      return;
    }
    // Nothing restarted: say why, and leave the session as it was.
    printTerminalNotice(sessionId, errorText(kind));
    store().setStatus(sessionId, session.status);
    setTerminalInput(sessionId, terminalInputFor(session.status));
  }
}

/** Closes a session (its whole process session ends); its tab and xterm go. */
export async function closeSession(sessionId: string): Promise<void> {
  if (!findSession(sessionId)) return;
  try {
    await api.closeSession(sessionId);
    forgetSession(sessionId);
  } catch (error) {
    const kind = toSessionErrorKind(error);
    if (isGone(kind)) forgetSession(sessionId);
    else printTerminalNotice(sessionId, errorText(kind));
  }
}

/** Renames a session. Resolves to why it was refused, or `null` when it was renamed. */
export async function renameSession(sessionId: string, name: string): Promise<SessionErrorKind | null> {
  const invalid = validateSessionName(name);
  if (invalid) return invalid;
  try {
    const renamed = await api.renameSession(sessionId, name.trim());
    store().setName(sessionId, renamed.name ?? name.trim());
    return null;
  } catch (error) {
    return toSessionErrorKind(error);
  }
}

/** Puts the tabs in this order (shown at once; back as they were if the backend refuses). */
export async function reorderSessions(sessionIds: string[]): Promise<void> {
  const before = store().sessions.map(({ id, tabOrder }) => ({ id, tabOrder }));
  store().setOrder(sessionIds.map((id, tabOrder) => ({ id, tabOrder })));
  try {
    store().setOrder(await api.reorderSessions(sessionIds));
  } catch (error) {
    console.warn("cannot reorder the sessions", error);
    store().setOrder(before);
  }
}

/** Closes the active session. */
export function closeActiveSession(): void {
  const { activeId } = store();
  if (activeId) void closeSession(activeId);
}

/** Starts renaming the active session where it shows: its pane's header, or else the sidebar. */
export function renameActiveSession(): void {
  const { activeId, sessions } = store();
  if (!activeId) return;
  const projectId = sessions.find((s) => s.id === activeId)?.projectId ?? null;
  const surface = isPaneShown(activeId, projectId) ? "pane" : "sidebar";
  const projects = useProjectsStore.getState();
  if (surface === "sidebar" && projectId && projects.isCollapsed(projectId)) projects.toggleCollapsed(projectId);
  useSessionsUiStore.getState().startRename(activeId, surface);
}
