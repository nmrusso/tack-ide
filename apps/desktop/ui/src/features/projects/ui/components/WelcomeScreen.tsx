import { useId } from "react";
import { useTranslation } from "react-i18next";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { BrandMark } from "@/shared/ui/atoms/brand-mark";
import { OpenFolderButton } from "./OpenFolderButton";
import { ProjectErrorAlert } from "./ProjectErrorAlert";
import { RecentProjects } from "./RecentProjects";

/**
 * Main area while no project is open: the logo, "Open folder…" (also `Ctrl+Shift+O`) and the recent projects
 * (a click reopens one). Empty until the backend says which projects are open, so a reload does not flash it.
 */
export function WelcomeScreen() {
  const { t } = useTranslation();
  const titleId = useId();
  const loaded = useProjectsStore((s) => s.loaded);

  if (!loaded) return <main className="min-h-0 flex-1 bg-background" />;

  return (
    <main
      aria-labelledby={titleId}
      className="flex min-h-0 flex-1 items-center justify-center bg-background p-6"
    >
      <div className="flex max-w-md flex-col items-center gap-4 text-center">
        <BrandMark />
        <h1 id={titleId} className="text-xl font-semibold">
          {t("projects.welcome.title")}
        </h1>
        <p className="text-sm text-muted-foreground">{t("projects.welcome.body")}</p>
        <OpenFolderButton />
        <ProjectErrorAlert className="w-full text-left" />
        <RecentProjects className="w-full text-left" />
      </div>
    </main>
  );
}
