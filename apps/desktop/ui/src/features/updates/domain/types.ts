import type { UpdateAvailable_Serialize, UpdateDownloadProgress_Serialize, UpdateErrorKind } from "@/bindings";

/** A newer signed release: its version, the running one, and its notes (Markdown) when it has them. */
export type AvailableUpdate = UpdateAvailable_Serialize;
/** Bytes downloaded so far, and the total when the server says it. */
export type DownloadProgress = UpdateDownloadProgress_Serialize;
export type { UpdateErrorKind };
