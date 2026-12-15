import type { ComponentProps } from "react";
import { cn } from "@/shared/lib/utils";
import { VisibleText } from "@/shared/ui/atoms/visible-text";

/** One line of a small diff: unchanged, added, removed, a hunk header (`@@ … @@`) or a file header. */
export interface InlineDiffLine {
  kind: "context" | "added" | "removed" | "hunk" | "meta";
  text: string;
}

type InlineDiffProps = Omit<ComponentProps<"div">, "children"> & {
  lines: readonly InlineDiffLine[];
  /** What screen readers hear before an added or removed line (translated by the caller). */
  labels: { added: string; removed: string };
  /** Draws a `+`/`-` column (for lines whose text has no sign of its own); long lines then wrap. */
  signs?: boolean;
};

const TONES: Record<InlineDiffLine["kind"], string> = {
  context: "",
  added: "bg-git-added/15 text-git-added",
  removed: "bg-git-deleted/15 text-git-deleted",
  hunk: "text-section-blue",
  meta: "font-semibold text-muted-foreground",
};

const SIGNS: Record<InlineDiffLine["kind"], string> = { context: " ", added: "+", removed: "-", hunk: " ", meta: " " };

/**
 * A few lines of a diff in the theme's git colors. Added and removed lines start with a visually
 * hidden label, so the change is not told by color alone. Without `signs` lines keep their columns
 * (the box scrolls sideways). Characters that do not show are marked with their code.
 * Its role and name come from the caller (a `figure` named after the file).
 */
export function InlineDiff({ lines, labels, signs = false, className, ...props }: InlineDiffProps) {
  return (
    <div className={cn("font-mono text-xs", className)} {...props}>
      {lines.map((line, index) => (
        <div
          key={index}
          data-diff={line.kind}
          className={cn(
            TONES[line.kind],
            signs ? "flex gap-2 px-2 break-all whitespace-pre-wrap" : "w-max min-w-full whitespace-pre",
          )}
        >
          {(line.kind === "added" || line.kind === "removed") && (
            <span className="sr-only">{`${labels[line.kind]}: `}</span>
          )}
          {signs && (
            <span aria-hidden className="w-2 shrink-0 text-muted-foreground select-none">
              {SIGNS[line.kind]}
            </span>
          )}
          <span>
            <VisibleText>{line.text}</VisibleText>
          </span>
        </div>
      ))}
    </div>
  );
}
