/** A line of the diff (the shape `InlineDiff` draws). */
export interface DiffLine {
  kind: "context" | "removed" | "added";
  text: string;
}

/** Above this many cells the alignment is skipped (an Edit's strings are usually a few lines). */
const MAX_CELLS = 2_000_000;

const linesOf = (text: string) => (text === "" ? [] : text.split("\n"));

/**
 * A line diff of two snippets (an `Edit`'s `old_string` → `new_string`): the longest common
 * subsequence kept as context, the rest removed then added. Huge snippets are not aligned.
 */
export function lineDiff(original: string, modified: string): DiffLine[] {
  const a = linesOf(original);
  const b = linesOf(modified);
  if (a.length * b.length > MAX_CELLS) {
    return [...a.map((text) => ({ kind: "removed" as const, text })), ...b.map((text) => ({ kind: "added" as const, text }))];
  }
  // lengths[i][j]: the LCS of a[i..] and b[j..].
  const lengths = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0));
  for (let i = a.length - 1; i >= 0; i -= 1) {
    const row = lengths[i] ?? [];
    const below = lengths[i + 1] ?? [];
    for (let j = b.length - 1; j >= 0; j -= 1) {
      row[j] = a[i] === b[j] ? (below[j + 1] ?? 0) + 1 : Math.max(below[j] ?? 0, row[j + 1] ?? 0);
    }
  }
  const out: DiffLine[] = [];
  let i = 0;
  let j = 0;
  while (i < a.length && j < b.length) {
    const left = a[i] ?? "";
    const right = b[j] ?? "";
    if (left === right) {
      out.push({ kind: "context", text: left });
      i += 1;
      j += 1;
    } else if ((lengths[i + 1]?.[j] ?? 0) >= (lengths[i]?.[j + 1] ?? 0)) {
      out.push({ kind: "removed", text: left });
      i += 1;
    } else {
      out.push({ kind: "added", text: right });
      j += 1;
    }
  }
  for (; i < a.length; i += 1) out.push({ kind: "removed", text: a[i] ?? "" });
  for (; j < b.length; j += 1) out.push({ kind: "added", text: b[j] ?? "" });
  return out;
}
