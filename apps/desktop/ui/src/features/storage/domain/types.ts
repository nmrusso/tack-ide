import type { StorageStatusView_Deserialize } from "@/bindings";

/** How the database startup went: `ready`, `newerThanApp` (read-only) or `failed` (nothing saved). */
export type StorageStatus = StorageStatusView_Deserialize;
