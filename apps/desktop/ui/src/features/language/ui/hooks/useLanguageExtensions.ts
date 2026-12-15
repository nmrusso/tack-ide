import type { Extension } from "@codemirror/state";
import { useEffect, useState } from "react";
import { useFolderTrust } from "@/features/projects";
import { languageExtensions, type LanguageFile } from "../actions/languageExtensions";

const NONE: readonly Extension[] = [];

/** Calls in flight by root + path + trust: an effect run twice (StrictMode) opens the document once. */
const inFlight = new Map<string, Promise<Extension[]>>();

function extensionsFor(file: LanguageFile, trusted: boolean | null): Promise<Extension[]> {
  const key = `${file.root}\n${file.path}\n${String(trusted)}`;
  let pending = inFlight.get(key);
  if (!pending) {
    pending = languageExtensions(file).finally(() => {
      inFlight.delete(key);
    });
    inFlight.set(key, pending);
  }
  return pending;
}

/**
 * The language-server extensions of an editor on `path` in `root` (`[]` until they are ready, or
 * when the file has no server). A stable array: give it to `CodeEditor.extraExtensions`.
 *
 * Asks once the folder's trust is known, and again whenever it changes, from anywhere: a document
 * refused as untrusted connects, and one whose trust was taken back loses its server.
 */
export function useLanguageExtensions(root: string, path: string): readonly Extension[] {
  const [loaded, setLoaded] = useState<{ key: string; extensions: readonly Extension[] } | null>(null);
  const key = `${root}\n${path}`;
  const folder = useFolderTrust(root);
  // `undefined`: not known yet; `null`: the backend could not say (it still decides about the server).
  const trusted = folder === undefined ? undefined : (folder?.trusted ?? null);

  useEffect(() => {
    if (trusted === undefined) return;
    let alive = true;
    extensionsFor({ root, path }, trusted).then(
      (extensions) => {
        if (alive) setLoaded({ key: `${root}\n${path}`, extensions });
      },
      (error: unknown) => {
        console.warn(`no language intelligence for ${path}`, error);
      },
    );
    return () => {
      alive = false;
    };
  }, [root, path, trusted]);

  return loaded?.key === key ? loaded.extensions : NONE;
}
