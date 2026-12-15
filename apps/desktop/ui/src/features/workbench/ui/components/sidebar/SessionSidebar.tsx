import { Plus } from "lucide-react";
import type { ComponentProps } from "react";
import { useTranslation } from "react-i18next";
import { useGitDecorations } from "@/features/changes";
import { FileTreePanel } from "@/features/files";
import { PartBoundary, DEFAULT_SIDEBAR_SPLIT, usePanelLayoutStore } from "@/features/layout";
import { OpenFolderButton, ProjectErrorAlert, ProjectList, useProjectsStore } from "@/features/projects";
import { ResourceButton } from "@/features/resources";
import {
  focusActiveSession,
  focusAfterMenu,
  NewSessionInProjectButton,
  openNewSessionDialog,
  ProjectSessionMenuItems,
} from "@/features/sessions";
import { SavedSessions, SessionSetMenuItems } from "@/features/session-sets";
import { useShortcutTitle } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { ResizableSplit } from "@/shared/ui/molecules/resizable-split";
import { useActiveContext } from "../../stores/activeContext";
import { WorkContextSelector } from "../WorkContextSelector";
import { ProjectSessionList } from "./ProjectSessionList";
import { SessionSidebarSlotsContext, useSessionSidebarSlots, type SessionSidebarSlots } from "./sidebarSlots";

/**
 * The sessions section: open projects, each a group with its sessions (each with its subagents
 * nested) and its saved session sets, and the actions to add more. Worktrees are never listed: the session owns its worktree.
 */
function SessionsSection() {
  const { t } = useTranslation();
  const hasProjects = useProjectsStore((s) => s.projects.length > 0);
  const newSession = t("layout.sidebar.newSession");
  const newSessionTitle = useShortcutTitle(newSession, "session.new");
  const { aboveProjects } = useSessionSidebarSlots();

  return (
    <section aria-label={t("layout.sidebar.sessions")} className="flex flex-col gap-3 p-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">
          {t("layout.sidebar.sessions")}
        </h2>
        {/* CPU and memory of each session (and the app's total). */}
        <div className="ml-auto min-w-0">
          <ResourceButton />
        </div>
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={newSession}
          title={newSessionTitle}
          disabled={!hasProjects}
          onClick={() => {
            openNewSessionDialog();
          }}
        >
          <Plus aria-hidden />
        </Button>
      </div>
      {/* Every live run of every project (the runs feature's), so they show whatever session is on screen. */}
      {aboveProjects && <PartBoundary part="part">{aboveProjects}</PartBoundary>}
      {hasProjects ? (
        <>
          <ProjectList
            renderContent={(project) => (
              <>
                <ProjectSessionList project={project} />
                <SavedSessions project={project} />
              </>
            )}
            renderActions={(project) => <NewSessionInProjectButton project={project} />}
            renderMenuItems={(project) => (
              <>
                <ProjectSessionMenuItems project={project} />
                <SessionSetMenuItems project={project} />
              </>
            )}
            onMenuClosed={focusAfterMenu}
          />
          {/* With no project open the welcome screen shows the error instead. */}
          <ProjectErrorAlert />
        </>
      ) : (
        <p className="text-sm text-muted-foreground">{t("layout.sidebar.empty")}</p>
      )}
      <OpenFolderButton variant="ghost" size="sm" className="justify-start" />
    </section>
  );
}

/**
 * The files section: the file tree of the work context (Auto: where the active session works; else
 * the pinned worktree; the active project's root without a session), with the context selector,
 * remembered per session (expanded folders, selection), `Esc` giving the keyboard back to the
 * session's terminal.
 */
function FilesSection() {
  const { t } = useTranslation();
  const context = useActiveContext();

  const heading = (
    <div className="flex min-w-0 items-center justify-between gap-2">
      <h2 className="text-xs font-semibold tracking-wide text-muted-foreground uppercase">{t("layout.sidebar.files")}</h2>
      <WorkContextSelector context={context} />
    </div>
  );
  // With a folder, the tree is the "Files" region itself (its header names the folder).
  if (context?.cwd) {
    return (
      <div className="flex h-full min-h-0 flex-col gap-2 p-3">
        {heading}
        <ColoredFileTree
          root={context.cwd}
          contextKey={context.key}
          visibilityKey={context.projectId}
          onEscape={focusActiveSession}
          className="min-h-0 flex-1"
        />
      </div>
    );
  }
  return (
    <section aria-label={t("layout.sidebar.files")} className="flex h-full min-h-0 flex-col gap-2 p-3">
      {heading}
      <p className="text-sm text-muted-foreground">{t("files.slot.empty")}</p>
    </section>
  );
}

const NO_SLOTS: SessionSidebarSlots = {};

/** The files tree, colored by its worktree's git status (live). */
function ColoredFileTree(props: ComponentProps<typeof FileTreePanel>) {
  return <FileTreePanel {...props} decorations={useGitDecorations(props.root)} />;
}

/**
 * Left sidebar, two resizable sections: the file tree of the active session (top) and the sessions
 * grouped by project (bottom). The split is remembered with the other panel sizes. `slots`: what
 * other features show in it (the composition root's).
 */
export function SessionSidebar({ slots = NO_SLOTS }: { slots?: SessionSidebarSlots }) {
  const { t } = useTranslation();
  const split = usePanelLayoutStore((s) => s.sidebarSplit);
  const setSplit = usePanelLayoutStore((s) => s.setSidebarSplit);
  return (
    <SessionSidebarSlotsContext value={slots}>
    <aside
      aria-label={t("layout.sidebar.label")}
      className="flex min-h-0 min-w-0 flex-col overflow-hidden border-r border-border bg-sidebar text-sidebar-foreground"
    >
      <ResizableSplit
        label={t("layout.sidebar.resize")}
        ratio={split}
        defaultRatio={DEFAULT_SIDEBAR_SPLIT}
        onRatioChange={setSplit}
        top={
          <PartBoundary part="panel">
            <FilesSection />
          </PartBoundary>
        }
        bottom={
          <PartBoundary part="panel">
            <SessionsSection />
          </PartBoundary>
        }
      />
    </aside>
    </SessionSidebarSlotsContext>
  );
}
