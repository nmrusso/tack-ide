import { useMemo } from "react";
import { cn } from "@/shared/lib/utils";

/** A block's most characters: the webview lays out only the blocks near the view. */
const BLOCK_LENGTH = 8_000;

/** `text` in blocks that end where a line does (a longer line is cut), none inside a character. */
function blocksOf(text: string): string[] {
  const blocks: string[] = [];
  for (let start = 0; start < text.length; ) {
    let end = start + BLOCK_LENGTH;
    if (end < text.length) {
      const lineEnd = text.lastIndexOf("\n", end - 1) + 1;
      if (lineEnd > start) end = lineEnd;
      else if (/[\uDC00-\uDFFF]/.test(text.charAt(end))) end -= 1;
    }
    blocks.push(text.slice(start, end));
    start = end;
  }
  return blocks;
}

/** A text of any length as it was written, wrapped to the room there is. */
export function PlainText({ text, className }: { text: string; className?: string }) {
  const blocks = useMemo(() => blocksOf(text), [text]);
  return (
    <div data-plain-text="" className={cn("wrap-anywhere whitespace-pre-wrap", className)}>
      {blocks.map((block, index) => (
        // Blocks never reorder: the index is their identity.
        <div key={index} className="[contain-intrinsic-size:auto_100px] [content-visibility:auto]">
          {block}
        </div>
      ))}
    </div>
  );
}
