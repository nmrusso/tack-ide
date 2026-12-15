import { Channel } from "@tauri-apps/api/core";
import { commands, events, type UpdateCommandError } from "@/bindings";
import { isCommandError } from "@/shared/adapters/commandError";
import type { AvailableUpdate, DownloadProgress } from "../domain/types";

/** Whether a rejection is the backend's `UpdateCommandError` (`{ kind, message }`). */
export const isUpdateCommandError = isCommandError<UpdateCommandError["kind"]>({
  disabled: true,
  noUpdate: true,
  busy: true,
  failed: true,
});

/**
 * A newer release, or `null` when the app is up to date or in-app updates are off (a `.deb`, or a
 * build without the updater key).
 */
export async function checkForUpdate(): Promise<AvailableUpdate | null> {
  return commands.checkForUpdate();
}

/**
 * Downloads, verifies and installs the update the user confirmed; it runs on the next start. The
 * download is reported on `onProgress`. Rejects with an `UpdateCommandError`.
 */
export async function installUpdate(onProgress: (progress: DownloadProgress) => void): Promise<void> {
  await commands.installUpdate(new Channel<DownloadProgress>(onProgress));
}

/** Restarts the app (sessions are saved for restore first). Resolving is not expected: the app exits. */
export async function restartApp(): Promise<void> {
  await commands.restartApp();
}

/** The startup check found a newer release. Resolves to the unsubscribe function. */
export async function onUpdateAvailable(listener: (update: AvailableUpdate) => void): Promise<() => void> {
  return events.updateAvailable.listen((event) => {
    listener(event.payload);
  });
}
