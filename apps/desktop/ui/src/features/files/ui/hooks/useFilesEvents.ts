import * as api from "@/features/files/adapters/filesApi";
import { useEditorStore } from "@/features/files/ui/stores/editorStore";
import { useFileTreeStore } from "@/features/files/ui/stores/fileTreeStore";
import { useSubscription } from "@/shared/hooks/useSubscription";

const nothingToEnd = () => undefined;

/**
 * Watches `root` and follows `files-changed` for it; resolves once both have started (either may have
 * failed) to the function that ends both.
 */
async function watchFiles(root: string, signal: AbortSignal): Promise<() => void> {
  let canonical: string | null = null;
  const listening = api
    .onFilesChanged((event) => {
      if (event.root !== canonical) return;
      void useFileTreeStore.getState().refreshPaths(event.paths);
      void useEditorStore.getState().externalChange(event.root, event.paths);
    })
    .catch((error: unknown) => {
      console.warn("cannot listen to file changes", error);
      return nothingToEnd;
    });
  const watching = api.watchRoot(root).then(
    (watched) => {
      canonical = watched;
      return () => {
        void api.unwatchRoot(root).catch(() => undefined);
      };
    },
    (error: unknown) => {
      console.warn("cannot watch the root", error);
      if (!signal.aborted) useFileTreeStore.setState({ error: { kind: "watchFailed", path: root } });
      return nothingToEnd;
    },
  );
  const [stopListening, stopWatching] = await Promise.all([listening, watching]);
  return () => {
    stopListening();
    stopWatching();
  };
}

/**
 * While mounted, watches `root` and routes its debounced change batches to the tree (refresh the
 * touched folders) and the editor (reload clean files, flag conflicts in dirty ones).
 */
export function useFilesEvents(root: string | null): void {
  useSubscription(root === null || root === "" ? null : (signal) => watchFiles(root, signal), root);
}
