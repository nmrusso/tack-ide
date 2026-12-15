/** Why a restore or discard failed, as the restore dialog explains it. */
export type RestoreErrorKind =
  | "notRestorable"
  | "storageReadOnly"
  | "storage"
  | "terminal"
  | "projectNotOpen"
  | "notFound"
  | "unexpected";

const EXPLAINED: readonly string[] = [
  "notRestorable",
  "storageReadOnly",
  "storage",
  "terminal",
  "projectNotOpen",
  "notFound",
] satisfies RestoreErrorKind[];

/** Whether the restore dialog has its own words for a backend error kind. */
export function isExplainedRestoreError(kind: string): kind is Exclude<RestoreErrorKind, "unexpected"> {
  return EXPLAINED.includes(kind);
}
