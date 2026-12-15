import type { AvailableUpdate, UpdateErrorKind } from "./types";

/** Where the offered update is: offered, downloading, installed (waiting for a restart), restarting. */
export type UpdatePhase =
  | { kind: "offered" }
  | { kind: "installing"; downloadedBytes: number; totalBytes: number | null }
  | { kind: "installFailed"; error: UpdateErrorKind }
  | { kind: "installed" }
  | { kind: "restarting" }
  | { kind: "restartFailed" };

/** No install is running or done: a new offer may replace the current one. */
export function isOpenToOffers(phase: UpdatePhase): boolean {
  return phase.kind === "offered" || phase.kind === "installFailed";
}

/** Downloading or restarting: Later is not offered. */
export function isBusy(phase: UpdatePhase): boolean {
  return phase.kind === "installing" || phase.kind === "restarting";
}

/** Whether the notice shows: a release was found and the user has not chosen Later. */
export function isUpdateShown(state: { update: AvailableUpdate | null; hidden: boolean }): boolean {
  return state.update !== null && !state.hidden;
}
