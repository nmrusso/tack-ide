import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";

/** The UI's source tree, which the architecture and duplicate tests read. */
export const UI_SRC = path.resolve(import.meta.dirname, "../src");

/** Every file under `root`, as `/`-separated paths relative to it. */
export function filesUnder(root: string): string[] {
  const files: string[] = [];
  const walk = (dir: string) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(full);
      else files.push(path.relative(root, full).split(path.sep).join("/"));
    }
  };
  walk(root);
  return files.sort();
}

/** Every `.ts`/`.tsx` file under `root` with its text, keyed by its path relative to `root`. */
export function readSources(root: string): Map<string, string> {
  return new Map(
    filesUnder(root)
      .filter((file) => /\.tsx?$/.test(file))
      .map((file) => [file, readFileSync(path.join(root, file), "utf8")]),
  );
}
