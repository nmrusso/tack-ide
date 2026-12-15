import { cn } from "@/shared/lib/utils";

/**
 * A path cut for middle truncation: its first folder (`head`, with its slash, and the leading `/` of
 * an absolute path), the folders after it (`middle`, ending in a slash) and its last part (`tail`).
 */
export function splitForMiddleTruncation(path: string): { head: string; middle: string; tail: string } {
  const last = path.lastIndexOf("/");
  if (last < 0) return { head: "", middle: "", tail: path };
  const tail = path.slice(last + 1);
  const folders = path.slice(0, last + 1);
  const first = folders.indexOf("/", folders.startsWith("/") ? 1 : 0);
  if (first < 0 || first === folders.length - 1) return { head: folders, middle: "", tail };
  return { head: folders.slice(0, first + 1), middle: folders.slice(first + 1), tail };
}

interface PathTextProps {
  path: string;
  /** The tooltip; the full path by default. */
  title?: string;
  className?: string;
}

/** How much of a long last part stays when even it has to give way (its end: `….test.vitest.ts`). */
const KEPT_END = 16;

/**
 * A path on one line (monospace) that, short of room, gives way in the middle: first the folders
 * between the first one and the last part, keeping their end (`apps/…/integration/name.ts`, down to
 * `apps/…/name.ts`); then the last part itself, in its middle, so its end (the extension) stays. The
 * first folder and that end only go when nothing else is left (clipped). Each step is strict: a part
 * only gives way once the ones before it are at their minimum (nested boxes, not shrink ratios). Its
 * text is the whole path (what screen readers and copy get) and so is its tooltip.
 */
export function PathText({ path, title = path, className }: PathTextProps) {
  const { head, middle, tail } = splitForMiddleTruncation(path);
  const cut = tail.length > KEPT_END * 2 ? tail.length - KEPT_END : tail.length;
  return (
    <span title={title} className={cn("flex min-w-0 overflow-hidden whitespace-nowrap", className)}>
      {head !== "" && (
        <span data-path-part="head" className="shrink-0">
          {head}
        </span>
      )}
      <span className="flex min-w-0 overflow-hidden">
        {middle !== "" && (
          // Truncated at its start (right to left, the text kept left to right), never narrower than
          // "…/", so a cut always shows where it is.
          <span data-path-part="middle" dir="rtl" className="min-w-[2.2ch] truncate">
            <bdi dir="ltr">{middle}</bdi>
          </span>
        )}
        <span
          data-path-part="tail"
          className={cn("flex shrink-0 overflow-hidden", middle !== "" ? "max-w-[calc(100%-2.2ch)]" : "max-w-full")}
        >
          <span className="min-w-[2.2ch] truncate">{tail.slice(0, cut)}</span>
          {cut < tail.length && <span className="max-w-full shrink-0 truncate">{tail.slice(cut)}</span>}
        </span>
      </span>
    </span>
  );
}
