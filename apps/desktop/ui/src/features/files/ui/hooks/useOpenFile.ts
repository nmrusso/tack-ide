import { useEffect } from "react";
import type { OpenFile } from "../../domain/openFile";
import { openFile, useEditorStore } from "@/features/files/ui/stores/editorStore";

/** The open file `path`, opening it (in the store) if nobody did yet. */
export function useOpenFile(root: string, path: string): OpenFile | undefined {
  const file = useEditorStore((s) => s.files.find((f) => f.path === path));
  useEffect(() => {
    if (!useEditorStore.getState().files.some((f) => f.path === path)) void openFile(root, path);
  }, [root, path]);
  return file;
}
