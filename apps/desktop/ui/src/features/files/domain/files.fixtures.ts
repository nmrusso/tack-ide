import type { DirectoryEntryView, FileContentView } from "@/bindings";

/** A visible, unignored entry of a listed folder, named after the last segment of `path`. */
export function directoryEntry(path: string, kind: "file" | "directory"): DirectoryEntryView {
  return {
    name: path.slice(path.lastIndexOf("/") + 1),
    path,
    kind,
    symlink: false,
    hidden: false,
    ignored: false,
    size: kind === "file" ? 10 : 0,
  };
}

/** A text file as `readFile` answers it, at version `hash`. */
export function textFile(content: string, hash = "h1"): FileContentView {
  return { kind: "text", content, version: { hash, modifiedMs: 1 } };
}
