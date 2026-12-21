import { useEffect } from "react";
import { create } from "zustand";
import { isInside, isSamePath, parentOf } from "@/shared/lib/paths";
import * as api from "../../adapters/filesApi";

const documentPath = /\.(?:mdx?|markdown|txt|csv|tsv|json|html?|pdf|docx?|xlsx?|pptx?|od[stp]|png|jpe?g|gif|webp|svg|zip)$/i;
export const useRecent = create<Record<string, string[]>>(() => ({}));

export function rememberFile(id: string, path: string) {
  useRecent.setState(state => ({
    [id]: [path, ...(state[id] ?? []).filter(p => !isSamePath(p, path))].slice(0, 100),
  }));
}

// File events identify the root, not the writer. Attribute changes to the selected
// session or one still working in the background, and verify deletions by folder.
export function useSessionFiles(id: string, root: string, enabled: boolean) {
  useEffect(() => {
    if (!enabled) return;
    let stopped = false;
    let canonical: string | undefined;
    const pending = new Map<string, Set<string>>();
    const watch = api.watchRoot(root).then(value => { canonical = value; }).catch(console.warn);
    const listen = api.onFilesChanged(event => {
      if (stopped || !canonical || !isSamePath(event.root, canonical)) return;
      const paths = event.paths.filter(p => documentPath.test(p) && isInside(root, p));
      for (const folder of new Set(paths.map(parentOf))) {
        const batch = new Set(pending.get(folder));
        for (const path of paths) if (parentOf(path) === folder) batch.add(path);
        pending.set(folder, batch);
        void api.listDirectory(root, folder, { showHidden: true, showIgnored: false }).then(entries => {
          if (stopped || pending.get(folder) !== batch) return;
          pending.delete(folder);
          const files = entries.filter(e => e.kind === "file").map(e => e.path);
          const changed = [...batch].filter(p => files.includes(p));
          useRecent.setState(state => ({
            [id]: [...new Set([...changed, ...(state[id] ?? []).filter(p =>
              parentOf(p) !== folder || files.includes(p))])].slice(0, 100),
          }));
        }).catch((error: unknown) => {
          if (pending.get(folder) === batch) pending.delete(folder);
          console.warn(error);
        });
      }
    }).catch(console.warn);
    return () => {
      stopped = true;
      void listen.then(stop => stop?.());
      void watch.then(() => canonical ? api.unwatchRoot(root) : undefined).catch(console.warn);
    };
  }, [id, root, enabled]);
}
