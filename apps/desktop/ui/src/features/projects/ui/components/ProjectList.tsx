import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView } from "@/bindings";
import { useProjectsStore } from "@/features/projects/ui/stores/projectsStore";
import { ProjectGroup } from "./ProjectGroup";

interface ProjectListProps {
  /** What goes inside each project's group (its sessions). A placeholder when not given. */
  renderContent?: (project: ProjectView) => ReactNode;
  /** Extra header buttons per project (shown on hover or focus). */
  renderActions?: (project: ProjectView) => ReactNode;
  /** Items at the top of each project's right-click menu. */
  renderMenuItems?: (project: ProjectView) => ReactNode;
  /** A project's menu closed (to give the keyboard back). */
  onMenuClosed?: () => void;
}

/** The open projects as collapsible sidebar groups, in the order they were opened. */
export function ProjectList({ renderContent, renderActions, renderMenuItems, onMenuClosed }: ProjectListProps) {
  const { t } = useTranslation();
  const projects = useProjectsStore((s) => s.projects);
  const activeProjectId = useProjectsStore((s) => s.activeProjectId);
  const collapsedIds = useProjectsStore((s) => s.collapsedIds);
  const setActive = useProjectsStore((s) => s.setActive);
  const toggleCollapsed = useProjectsStore((s) => s.toggleCollapsed);
  const closeProject = useProjectsStore((s) => s.closeProject);
  const openSettings = useProjectsStore((s) => s.setSettingsOpen);

  return (
    <ul aria-label={t("projects.list.label")} className="flex flex-col gap-2">
      {projects.map((project) => (
        <ProjectGroup
          key={project.id}
          project={project}
          active={project.id === activeProjectId}
          collapsed={collapsedIds.includes(project.id)}
          onActivate={() => {
            setActive(project.id);
          }}
          onToggleCollapsed={() => {
            toggleCollapsed(project.id);
          }}
          onClose={() => {
            void closeProject(project.id);
          }}
          onOpenSettings={() => {
            openSettings(project.id);
          }}
          actions={renderActions?.(project)}
          menuItems={renderMenuItems?.(project)}
          onMenuClosed={onMenuClosed}
        >
          {renderContent ? (
            renderContent(project)
          ) : (
            <p className="text-xs text-muted-foreground">{t("projects.group.noSessions")}</p>
          )}
        </ProjectGroup>
      ))}
    </ul>
  );
}
