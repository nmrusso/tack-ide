import type { ChangesErrorKind, RevisionContentView } from "@/bindings";
import type { AgentRun } from "@/features/agents";
import type { SessionView } from "@/features/sessions";
import type { DiffSource } from "./diffSources";

/** Why something could not be read: the backend's kind, or `unexpected` (the IPC itself broke). */
export type ChangesErrorReason = ChangesErrorKind | "unexpected";

export type LoadStatus = "idle" | "loading" | "ready" | "failed";

/** What the Changes tab shows: this worktree, every worktree of the repository, or two compared. */
export type ChangesView = "worktree" | "overview" | "compare";

/** How the diff is laid out: the two sides next to each other, or interleaved in one editor. */
export type DiffMode = "split" | "unified";

export interface OpenDiff {
  source: DiffSource;
  status: LoadStatus;
  /** The sides as last read; kept while a reload is in flight so the viewer does not flicker. */
  left: RevisionContentView | null;
  right: RevisionContentView | null;
  error: ChangesErrorReason | null;
}

/** Whose work a review in the popped-out diff is about (the main window's active session and subagent). */
export interface DiffWindowReview {
  session: SessionView;
  subagent: AgentRun | null;
}

/** What the popped-out diff shows. */
export interface DiffWindowState {
  source: DiffSource | null;
  mode: DiffMode;
  review: DiffWindowReview | null;
}

/** Why the diff could not move to its own window: the window could not be made. */
export type DiffWindowFailure = "cannotOpen";

/** A side of a diff: `old` (before the change) or `new` (after it). */
export type DiffEditorSide = "old" | "new";

/** Lines picked on one side of a diff (1-based, inclusive), with their text joined by `\n`. */
export interface DiffLinePick {
  side: DiffEditorSide;
  startLine: number;
  endLine: number;
  snippet: string;
}

/** A block shown under a line of one side (e.g. a comment thread); `from`–`line` are marked. */
export interface DiffBlock {
  key: string;
  side: DiffEditorSide;
  line: number;
  from: number;
}

/**
 * What a diff offers besides the text: a "+" in a gutter to pick lines (click, or drag over a
 * range; inside the selection it picks the selected lines), and blocks under lines whose DOM the
 * caller fills (React portals).
 */
export interface DiffAnnotations {
  /** The sides whose lines can be picked. */
  pickable: readonly DiffEditorSide[];
  /** The "+"'s tooltip. */
  pickLabel: string;
  onPick: (pick: DiffLinePick) => void;
  /** A block's DOM node was mounted (`host`) or removed (`null`). */
  onBlockHost: (key: string, host: HTMLElement | null) => void;
}
