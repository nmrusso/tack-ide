import { toVisible } from "@/shared/lib/invisibleCharacters";
import type { PendingRequest, RequestDetail } from "./types";
import { unshownFieldsOf } from "./unshownFields";

/** The longest text that can be read at a glance (it wraps, it is never cut). */
const GLANCE_CHARS = 160;

/** What a request is about, in short texts that leave nothing of it out. */
export interface WholeRequest {
  text: string;
  /** What the agent says of it (a command's description, what it looks for in a page). */
  note: string | null;
}

function textsOf(detail: RequestDetail): WholeRequest | null {
  switch (detail.kind) {
    case "command":
      // Both change what is approved, and the inbox has a warning and a label for them.
      return detail.sandboxDisabled || detail.runInBackground ? null : { text: detail.command, note: detail.description };
    case "file":
      return { text: detail.filePath, note: null };
    case "webFetch":
      return { text: detail.url, note: detail.prompt };
    case "webSearch":
      return { text: detail.query, note: null };
    default:
      return null;
  }
}

const atAGlance = (text: string) => !text.includes("\n") && toVisible(text).length <= GLANCE_CHARS;

/**
 * The whole of a permission request when a line or two can show it, else `null`: an allow approves the
 * whole tool input, so it is offered only next to this (TECHNICAL.md §3.5 Inbox, "Nothing is approved
 * unseen"). Never whole: more than one line or too long, a change to a file, a tool without a typed
 * detail, and one with a field the detail does not show. The common harmless fields (`unshownFieldsOf`,
 * `plain`) are for the caller to show beside it.
 */
export function shownWhole(request: PendingRequest): WholeRequest | null {
  if (request.kind !== "permission" || unshownFieldsOf(request).unknown.length > 0) return null;
  const whole = textsOf(request.detail);
  return whole && atAGlance(whole.text) && atAGlance(whole.note ?? "") ? whole : null;
}
