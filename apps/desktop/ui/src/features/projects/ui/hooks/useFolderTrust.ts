import { useEffect, useState } from "react";
import { getFolderTrust } from "@/features/projects/adapters/projectsApi";
import type { FolderTrust } from "@/features/projects/domain/types";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";

/**
 * Whether the folder `path` is trusted, and the project that decides it, live: read again when a
 * project opens, closes or changes its trust. `undefined` until it is known, `null` when the backend
 * could not say.
 */
export function useFolderTrust(path: string): FolderTrust | null | undefined {
  const projects = useProjectsStore((s) => s.projects);
  const revision = useProjectsStore((s) => s.trustRevision);
  const [read, setRead] = useState<{ path: string; folder: FolderTrust | null } | null>(null);

  useEffect(() => {
    let alive = true;
    getFolderTrust(path).then(
      (folder) => {
        if (alive) setRead({ path, folder });
      },
      (error: unknown) => {
        console.warn(`cannot tell whether ${path} is trusted`, error);
        if (alive) setRead({ path, folder: null });
      },
    );
    return () => {
      alive = false;
    };
  }, [path, projects, revision]);

  return read?.path === path ? read.folder : undefined;
}
