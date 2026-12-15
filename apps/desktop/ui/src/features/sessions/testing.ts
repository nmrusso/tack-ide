/** Test entry of the sessions feature (R6, R9): fakes, fixtures, and what other tests drive. */
export {
  emitSessionChange,
  mockSessionsApi,
  resetSessionsApiFake,
  seedOpenSessions,
  sessionOutput,
} from "./adapters/sessionsApi.fake";
export { mockRestoreApi, resetRestoreApiFake, seedRestorableSessions } from "./adapters/restoreApi.fake";
export {
  CLAUDE,
  CLAUDE_DEFAULTS,
  CODEX,
  CODEX_DEFAULTS,
  CODEX_MISSING,
  session,
  three,
} from "./domain/sessions.fixtures";
export type { LocationSource, RestorableSession } from "./domain/types";
export { useSessionsEvents } from "./ui/hooks/useSessionsEvents";
