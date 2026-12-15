import type { TranscriptEntry } from "./types";

/** What a tool returned (its text cut by the backend when long). */
export interface ToolResult {
  text: string;
  isError: boolean;
  truncated: boolean;
}

/**
 * One step of a subagent's work as the view shows it: the prompt, a message, a tool call with its
 * result once it arrives, a result whose call came before the page read, or a line not understood.
 * `key` is unique in the timeline (one transcript line may hold several entries).
 */
export type TimelineItem =
  | { kind: "prompt"; key: string; text: string }
  | { kind: "message"; key: string; text: string }
  | { kind: "tool"; key: string; name: string; summary: string; result: ToolResult | null }
  | { kind: "result"; key: string; result: ToolResult }
  | { kind: "raw"; key: string; text: string; truncated: boolean };

/** How a tool call is shown: a command, a file written or read, a search, a URL, a subagent… */
export type ToolKind = "shell" | "edit" | "read" | "search" | "web" | "agent" | "other";

const TOOL_KINDS: Readonly<Record<string, ToolKind>> = {
  Bash: "shell",
  BashOutput: "shell",
  Edit: "edit",
  MultiEdit: "edit",
  Write: "edit",
  NotebookEdit: "edit",
  Read: "read",
  NotebookRead: "read",
  Grep: "search",
  Glob: "search",
  WebFetch: "web",
  WebSearch: "web",
  Agent: "agent",
  Task: "agent",
};

export function toolKind(name: string): ToolKind {
  return TOOL_KINDS[name] ?? "other";
}

/**
 * A timeline being built from a transcript read in pages: its items, and what appending more needs.
 * Appending keeps every item already there as the same object, except a call whose result arrives, so
 * a view memoized on its items redraws only what changed.
 */
export interface Timeline {
  readonly items: readonly TimelineItem[];
  /** Where each tool call sits in `items`, by `toolUseId` (a later result joins it). */
  readonly calls: ReadonlyMap<string, number>;
  /** How many items each transcript line gave so far (keys stay unique when a line holds several). */
  readonly perLine: ReadonlyMap<number, number>;
  /** How many entries went in. */
  readonly entryCount: number;
}

export const EMPTY_TIMELINE: Timeline = { items: [], calls: new Map(), perLine: new Map(), entryCount: 0 };

/**
 * `timeline` with `entries` after it: each tool result joins the call with its `toolUseId` (in the
 * call's place, even when the call came in an earlier page); a result with no such call before it
 * stays on its own. `timeline` itself is left as it was.
 */
export function appendToTimeline(timeline: Timeline, entries: readonly TranscriptEntry[]): Timeline {
  if (entries.length === 0) return timeline;
  const items = [...timeline.items];
  const calls = new Map(timeline.calls);
  const perLine = new Map(timeline.perLine);
  const keyOf = (line: number) => {
    const index = perLine.get(line) ?? 0;
    perLine.set(line, index + 1);
    return `${line}:${index}`;
  };

  for (const entry of entries) {
    const key = keyOf(entry.line);
    switch (entry.kind) {
      case "userText":
        items.push({ kind: "prompt", key, text: entry.text });
        break;
      case "assistantText":
        items.push({ kind: "message", key, text: entry.text });
        break;
      case "toolUse":
        if (entry.toolUseId !== null) calls.set(entry.toolUseId, items.length);
        items.push({ kind: "tool", key, name: entry.name, summary: entry.summary, result: null });
        break;
      case "toolResult": {
        const result: ToolResult = { text: entry.text, isError: entry.isError, truncated: entry.truncated };
        const at = entry.toolUseId === null ? undefined : calls.get(entry.toolUseId);
        if (at !== undefined) {
          const call = items[at];
          if (call?.kind === "tool" && call.result === null) {
            items[at] = { ...call, result };
            break;
          }
        }
        items.push({ kind: "result", key, result });
        break;
      }
      case "raw":
        items.push({ kind: "raw", key, text: entry.text, truncated: entry.truncated });
        break;
    }
  }
  return { items, calls, perLine, entryCount: timeline.entryCount + entries.length };
}

/** The transcript's entries as a timeline, all at once (see `appendToTimeline`). */
export function buildTimeline(entries: readonly TranscriptEntry[]): readonly TimelineItem[] {
  return appendToTimeline(EMPTY_TIMELINE, entries).items;
}

type DiffLineKind = "added" | "removed" | "hunk" | "meta" | "context";

/** A line of a tool's diff output (the shape `InlineDiff` draws). */
export interface DiffLine {
  kind: DiffLineKind;
  text: string;
}

const HUNK = /^@@ .* @@/;
const META = /^(diff --git |index |--- |\+\+\+ |new file mode|deleted file mode|similarity index|rename (from|to) )/;

/** A tool's output read as a unified diff (`git diff`), line by line; `null` when it is not one. */
export function diffLines(text: string): DiffLine[] | null {
  const lines = text.replace(/\n$/, "").split("\n");
  if (!lines.some((line) => HUNK.test(line) || line.startsWith("diff --git "))) return null;
  return lines.map((line): DiffLine => {
    if (HUNK.test(line)) return { kind: "hunk", text: line };
    if (META.test(line)) return { kind: "meta", text: line };
    if (line.startsWith("+")) return { kind: "added", text: line };
    if (line.startsWith("-")) return { kind: "removed", text: line };
    return { kind: "context", text: line };
  });
}

/** How many lines an output has (a trailing newline does not count as one more). */
export function outputLineCount(text: string): number {
  if (text === "") return 0;
  return text.replace(/\n$/, "").split("\n").length;
}
