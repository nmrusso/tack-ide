import { visibleParts } from "@/shared/lib/invisibleCharacters";

/**
 * Text the user decides on (a command, a path, a message) that someone else wrote: the characters
 * it holds without showing them are drawn as a mark with their code (`U+202E`).
 */
export function VisibleText({ children: text }: { children: string }) {
  return visibleParts(text).map((part, index) =>
    part.hidden ? (
      <mark key={index} className="mx-px rounded-sm bg-warning/25 px-0.5 font-mono text-warning">
        {part.text}
      </mark>
    ) : (
      part.text
    ),
  );
}
