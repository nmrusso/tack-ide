import { baseName, parentOf } from "@/shared/lib/paths";
import type { SessionDocument } from "./types";

const KINDS: Readonly<Record<string, SessionDocument["kind"]>> = {
  png: "image",
  md: "markdown",
  csv: "table",
  tsv: "table",
  txt: "text",
  pdf: "system",
};

/** A document an agent wrote at `path`, its kind told by its extension. */
export function sessionDocument(path: string, overrides: Partial<SessionDocument> = {}): SessionDocument {
  return {
    path,
    name: baseName(path),
    folder: parentOf(path),
    kind: KINDS[path.split(".").at(-1) ?? ""] ?? "text",
    origin: "written",
    firstAt: 1_000,
    lastAt: 1_000,
    missing: false,
    ...overrides,
  };
}
