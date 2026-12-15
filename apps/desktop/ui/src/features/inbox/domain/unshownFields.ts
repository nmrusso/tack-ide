import type { PendingRequest } from "./types";

/** A field of the input the detail has no place for, harmless and common: shown as a plain detail. */
export interface PlainField {
  name: "timeout" | "offset" | "limit";
  value: number;
}

export interface UnshownFields {
  plain: PlainField[];
  /** Every other field, by path: the user is told to look at the full input. */
  unknown: string[];
}

/** The common fields of each detail: a Bash call's time limit (ms) and the part of a file a Read reads. */
const COMMON: Partial<Record<PendingRequest["detail"]["kind"], readonly PlainField["name"][]>> = {
  command: ["timeout"],
  file: ["offset", "limit"],
};

function readInput(json: string): Record<string, unknown> {
  try {
    const input: unknown = JSON.parse(json);
    return typeof input === "object" && input !== null ? (input as Record<string, unknown>) : {};
  } catch {
    return {};
  }
}

/**
 * The fields a request's detail leaves out (`unshownFields`), the common ones apart with their value.
 * One with a value that is not a plain number is not the common one: it counts as unknown.
 */
export function unshownFieldsOf(request: PendingRequest): UnshownFields {
  const fields: UnshownFields = { plain: [], unknown: [] };
  if (request.unshownFields.length === 0) return fields;
  const input = readInput(request.toolInputJson);
  const common = COMMON[request.detail.kind] ?? [];
  for (const path of request.unshownFields) {
    const name = common.find((field) => field === path);
    const value = name === undefined ? undefined : input[name];
    if (name !== undefined && typeof value === "number") fields.plain.push({ name, value });
    else fields.unknown.push(path);
  }
  return fields;
}
