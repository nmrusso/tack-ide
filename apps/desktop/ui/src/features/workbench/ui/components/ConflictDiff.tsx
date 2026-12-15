import { DiffView } from "@/features/changes";
import type { CompareProps } from "@/features/files";

/** A conflict's two versions (the disk's and the buffer), side by side in the changes' diff view. */
export function ConflictDiff(props: CompareProps) {
  return <DiffView {...props} mode="split" />;
}
