import { sessionContextKey, type WorkContext } from "./workContext";

/**
 * A work context as the workbench computes it: on Auto, nothing pinned or locked. With a session it is
 * the session's own (`key` follows it); without one, the project's root.
 */
export function workContext(overrides: Partial<WorkContext> & Pick<WorkContext, "projectId" | "cwd">): WorkContext {
  const sessionId = overrides.sessionId ?? null;
  return {
    sessionId,
    sessionName: null,
    agentId: null,
    branch: null,
    pinned: false,
    locked: false,
    autoCwd: overrides.cwd,
    key: sessionId === null ? `project:${overrides.projectId}` : sessionContextKey(sessionId),
    origin: null,
    ...overrides,
  };
}
