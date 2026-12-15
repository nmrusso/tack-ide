import type {
  CreateSessionCommand_Deserialize,
  LaunchOptionsView_Serialize,
  LocationSourceView_Serialize,
  RestorableSessionView_Deserialize,
  SessionChangedEvent_Serialize,
  SessionCommandError,
  SessionLocationView_Serialize,
  SessionView_Serialize,
} from "@/bindings";

/** A session as the backend reports it. */
export type SessionView = SessionView_Serialize;
export type SessionChange = SessionChangedEvent_Serialize;
export type CreateSessionRequest = CreateSessionCommand_Deserialize;
/** The CLI options a session launches with (tagged by `provider`); absent optional fields are not passed. */
export type LaunchOptions = LaunchOptionsView_Serialize;

/**
 * Where a session's agent works now: its folder (a worktree it moved to), the branch there, and what
 * placed it there (`source`: its launch, the app restoring it, its own agent) since when (`since`, ms).
 */
export type SessionLocation = SessionLocationView_Serialize;
/** What placed a session where it works now. */
export type LocationSource = LocationSourceView_Serialize;

/** A session the previous run left open, saying whether it can be restored. */
export type RestorableSession = RestorableSessionView_Deserialize;
/** A session of the previous run, running again. */
export type RestoredSession = SessionView_Serialize;

/** Why a session action failed: the backend's kind, or `unexpected` (IPC broke). */
export type SessionErrorKind = SessionCommandError["kind"] | "unexpected";

/** Why a session was not created; `message` is the backend's (only a path, for the kinds about a folder). */
export interface SessionRefusal {
  kind: SessionErrorKind;
  message: string;
}
