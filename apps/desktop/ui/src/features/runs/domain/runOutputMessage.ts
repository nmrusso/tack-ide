import type { TFunction } from "i18next";

/**
 * The message "Send to session" types into a run's session (TECHNICAL.md §5, Runs and preview):
 * what happened to the run, its command and folder, then its output (or the selection) in a
 * fenced block — capped, colors removed. Pure.
 */

/** How much output goes: the last lines, and at most this many UTF-8 bytes of them. */
export const OUTPUT_CAP = { lines: 200, bytes: 16 * 1024 } as const;

/** What is sent: the user's selection, or the output of the run's current process. */
export type RunMessageSource = { kind: "selection"; text: string } | { kind: "output"; lines: readonly string[] };

export interface RunMessageInput {
  name: string;
  /** Its status in words (`Exited with code 1`). */
  status: string;
  /** Its exit code when it exited by itself with a non-zero one (the message then asks for a fix). */
  exitCode: number | null;
  /** The subagent whose worktree it runs in, when it is one's. */
  subagent: string | null;
  /** Its configuration's command, when known. */
  command: string | null;
  /** Where it runs (the worktree, and the configuration's folder in it). */
  folder: string;
  source: RunMessageSource;
}

// Escape sequences: CSI (colors, cursor moves), OSC (titles, links; ended by BEL or ST), and the
// two-character ones.
// eslint-disable-next-line no-control-regex -- matching terminal escape sequences is the point
const ANSI = /\x1b\[[0-?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\x1b[@-Z\\-_]/g;

/** `text` without terminal escape sequences and carriage returns. */
export function stripAnsi(text: string): string {
  return text.replace(ANSI, "").replace(/\r/g, "");
}

const encoder = new TextEncoder();
const byteLength = (text: string) => encoder.encode(text).length;

/**
 * The end of `lines` that fits `cap` (empty lines around it dropped, trailing spaces trimmed), and
 * whether anything was left out.
 */
export function tailOf(
  lines: readonly string[],
  cap: { lines: number; bytes: number },
): { lines: string[]; cut: boolean } {
  const clean = lines.map((line) => stripAnsi(line).trimEnd());
  let first = clean.findIndex((line) => line !== "");
  if (first < 0) return { lines: [], cut: false };
  let last = clean.length - 1;
  while (clean[last] === "") last -= 1;
  const all = clean.slice(first, last + 1);
  first = Math.max(0, all.length - cap.lines);
  const kept = all.slice(first);
  let bytes = byteLength(kept.join("\n"));
  while (kept.length > 1 && bytes > cap.bytes) {
    bytes -= byteLength(kept.shift() ?? "") + 1;
  }
  const only = kept[0] ?? "";
  if (kept.length === 1 && bytes > cap.bytes) kept[0] = only.slice(only.length - cap.bytes);
  return { lines: kept, cut: kept.length < all.length || kept[0] !== only };
}

/** A code fence longer than any run of backticks in `text` (at least three). */
function fenceFor(text: string): string {
  const longest = Math.max(0, ...(text.match(/`+/g) ?? []).map((run) => run.length));
  return "`".repeat(Math.max(3, longest + 1));
}

/** The message, in the user's language; `null` when there is nothing to send. */
export function composeRunMessage(t: TFunction, input: RunMessageInput): string | null {
  const raw = input.source.kind === "selection" ? input.source.text.split("\n") : input.source.lines;
  const { lines, cut } = tailOf(raw, OUTPUT_CAP);
  if (lines.length === 0) return null;

  const values = { name: input.name, status: input.status, code: input.exitCode ?? 0, subagent: input.subagent ?? "" };
  const what = input.source.kind === "selection" ? "selection" : input.exitCode !== null ? "failed" : "output";
  const header =
    input.subagent === null
      ? t(`runs.send.message.headers.${what}`, values)
      : t(`runs.send.message.headers.${what}Subagent`, values);
  const label =
    input.source.kind === "selection"
      ? t("runs.send.message.labels.selection")
      : cut
        ? t("runs.send.message.labels.outputCut", { count: lines.length })
        : t("runs.send.message.labels.output");
  const body = lines.join("\n");
  const fence = fenceFor(body);
  return [
    header,
    ...(input.command !== null ? [t("runs.send.message.command", { command: input.command })] : []),
    t("runs.send.message.folder", { folder: input.folder }),
    "",
    `${label}:`,
    fence,
    body,
    fence,
  ].join("\n");
}
