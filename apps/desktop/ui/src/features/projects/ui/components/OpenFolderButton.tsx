import { FolderOpen } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { KeyHint } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import type { ComponentProps } from "react";

type OpenFolderButtonProps = Pick<ComponentProps<typeof Button>, "variant" | "size" | "className">;

/** "Open folder…" with its shortcut hint; disabled while a folder is being picked or opened. */
export function OpenFolderButton(props: OpenFolderButtonProps) {
  const { t } = useTranslation();
  const opening = useProjectsStore((s) => s.opening);
  const openFolder = useProjectsStore((s) => s.openFolder);

  return (
    <Button
      {...props}
      disabled={opening}
      onClick={() => {
        void openFolder();
      }}
    >
      <FolderOpen aria-hidden />
      <span>{opening ? t("projects.opening") : t("projects.openFolder")}</span>
      <KeyHint shortcut="project.open" />
    </Button>
  );
}
