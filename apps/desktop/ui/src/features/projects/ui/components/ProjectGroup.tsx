import { ChevronDown, ChevronRight, X } from "lucide-react";
import { useId, useRef, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView } from "@/bindings";
import { Button } from "@/shared/ui/atoms/button";
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "@/shared/ui/atoms/context-menu";

interface ProjectGroupProps {
  project: ProjectView;
  active: boolean;
  collapsed: boolean;
  onActivate: () => void;
  onToggleCollapsed: () => void;
  onClose: () => void;
  /** Opens the project's settings (worktree mode); its menu item shows when given. */
  onOpenSettings?: (() => void) | undefined;
  /** Extra header buttons (new session here), shown on hover or focus like the close button. */
  actions?: ReactNode;
  /** Items at the top of the header's right-click menu (new sessions); "Close project" follows. */
  menuItems?: ReactNode;
  /** The menu closed: put the keyboard back where it belongs (it does not go back to the header). */
  onMenuClosed?: (() => void) | undefined;
  /** The project's sessions. Stays mounted (hidden) while the group is collapsed. */
  children?: ReactNode;
}

/**
 * One project in the sidebar: header (collapse, name with its root as tooltip, extra actions, close;
 * right-click for its menu: new sessions, settings, close) over its sessions.
 */
export function ProjectGroup({
  project,
  active,
  collapsed,
  onActivate,
  onToggleCollapsed,
  onClose,
  onOpenSettings,
  actions,
  menuItems,
  onMenuClosed,
  children,
}: ProjectGroupProps) {
  const { t } = useTranslation();
  const bodyId = useId();
  const closeLabel = t("projects.group.close", { name: project.name });
  // Opened once the menu has closed: its focus trap would take the keyboard from the dialog.
  const settingsAfterMenu = useRef(false);

  return (
    <li aria-label={project.name} className="flex flex-col gap-1">
      <ContextMenu>
        <ContextMenuTrigger asChild>
          <div className="group flex items-center gap-1">
            <Button
              variant="ghost"
              size="icon-xs"
              aria-expanded={!collapsed}
              aria-controls={bodyId}
              aria-label={
                collapsed
                  ? t("projects.group.expand", { name: project.name })
                  : t("projects.group.collapse", { name: project.name })
              }
              onClick={onToggleCollapsed}
            >
              {collapsed ? <ChevronRight aria-hidden /> : <ChevronDown aria-hidden />}
            </Button>
            <button
              type="button"
              title={project.root}
              aria-current={active ? "true" : undefined}
              onClick={onActivate}
              className="min-w-0 flex-1 truncate rounded-sm px-1 text-left text-sm font-medium text-muted-foreground hover:text-foreground aria-[current=true]:text-foreground"
            >
              {project.name}
            </button>
            {actions}
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={closeLabel}
              title={closeLabel}
              onClick={onClose}
              className="opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
            >
              <X aria-hidden />
            </Button>
          </div>
        </ContextMenuTrigger>
        <ContextMenuContent
          aria-label={t("projects.menu.label", { name: project.name })}
          onCloseAutoFocus={(event) => {
            event.preventDefault();
            if (settingsAfterMenu.current) onOpenSettings?.();
            else onMenuClosed?.();
            settingsAfterMenu.current = false;
          }}
        >
          {menuItems && (
            <>
              {menuItems}
              <ContextMenuSeparator />
            </>
          )}
          {onOpenSettings && (
            <ContextMenuItem
              onSelect={() => {
                settingsAfterMenu.current = true;
              }}
            >
              {t("projects.menu.settings")}
            </ContextMenuItem>
          )}
          <ContextMenuItem onSelect={onClose}>{t("projects.menu.close")}</ContextMenuItem>
        </ContextMenuContent>
      </ContextMenu>
      <div id={bodyId} hidden={collapsed} className="pl-6">
        {children}
      </div>
    </li>
  );
}
