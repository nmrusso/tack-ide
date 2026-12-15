import { useRef } from "react";
import { useTranslation } from "react-i18next";
import { DialogBoundary } from "@/features/layout";
import { openFile } from "@/features/files";
import { TrustSettingsPage, useProjectsStore, WorktreeSettingsPage, type ProjectSettingsSection } from "@/features/projects";
import { useDialogOverlay } from "@/shared/state/overlays";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/ui/atoms/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/ui/atoms/tabs";
import { useActiveContext } from "../stores/activeContext";
import type { ProjectSettingsPageProps, ProjectSettingsPages } from "./projectSettingsPages";

const SECTIONS: readonly ProjectSettingsSection[] = ["worktrees", "artifacts", "run", "trust"];

function isSection(value: string): value is ProjectSettingsSection {
  return (SECTIONS as readonly string[]).includes(value);
}

/** The dialog's pages: Worktrees and Trust (the projects feature's), the Artifacts and Run slots between them. */
function SettingsPages({
  pages,
  project,
  context,
  onDone,
  onEditFile,
}: ProjectSettingsPageProps & { pages: ProjectSettingsPages; onDone: () => void }) {
  const { t } = useTranslation();
  const section = useProjectsStore((s) => s.settingsSection);
  const { artifacts: ArtifactsPage, run: RunPage } = pages;

  return (
    <Tabs
      orientation="vertical"
      value={section}
      onValueChange={(value) => {
        if (isSection(value)) useProjectsStore.getState().setSettingsSection(value);
      }}
      className="min-h-0 flex-1 flex-row gap-0"
    >
      <TabsList
        variant="line"
        aria-label={t("projects.worktrees.settings.pages")}
        className="w-40 shrink-0 items-stretch border-r border-border p-2"
      >
        {SECTIONS.map((value) => (
          <TabsTrigger key={value} value={value} className="flex-none justify-start px-3 py-1.5">
            {t(`projects.worktrees.settings.sections.${value}`)}
          </TabsTrigger>
        ))}
      </TabsList>
      <div className="min-h-0 min-w-0 flex-1 overflow-auto px-6 py-4">
        {SECTIONS.map((value) => (
          <TabsContent key={value} value={value}>
            {value === "worktrees" ? (
              <WorktreeSettingsPage project={project} onDone={onDone} />
            ) : value === "artifacts" ? (
              <ArtifactsPage project={project} context={context} onEditFile={onEditFile} />
            ) : value === "run" ? (
              <RunPage project={project} context={context} onEditFile={onEditFile} />
            ) : (
              <TrustSettingsPage project={project} />
            )}
          </TabsContent>
        ))}
      </div>
    </Tabs>
  );
}

interface ProjectSettingsDialogProps {
  /** The Artifacts and Run pages (the composition root passes the workflows' and the runs' own). */
  pages: ProjectSettingsPages;
  /** Closing gives the keyboard here (the active terminal), unless it closed to open a file. */
  onClosed?: () => void;
}

/**
 * Project settings (from the project's right-click menu): Worktrees — whether new sessions get their
 * own worktree (Off, always, or asked in the New session dialog) and how it is named —, Artifacts —
 * the project's workflow profile —, Run — its run configurations — and Trust — whether the user trusts
 * the project's folder. Both slot pages get the work context. Closing it gives the keyboard to `onClosed` (the active terminal), unless it closed to
 * open a file in the editor.
 */
export function ProjectSettingsDialog({ pages, onClosed }: ProjectSettingsDialogProps) {
  const { t } = useTranslation();
  const projectId = useProjectsStore((s) => s.settingsProjectId);
  const project = useProjectsStore((s) => s.projects.find((p) => p.id === s.settingsProjectId));
  const setOpen = useProjectsStore((s) => s.setSettingsOpen);
  const context = useActiveContext();
  const shown = projectId !== null && project !== undefined;
  useDialogOverlay("project-settings", shown);
  /** The dialog closed to open a file: the editor takes the keyboard, not the terminal. */
  const toEditor = useRef(false);
  const close = () => {
    setOpen(null);
  };
  const editFile = (root: string, path: string) => {
    toEditor.current = true;
    close();
    void openFile(root, path, { focus: true });
  };

  return (
    <Dialog
      open={shown}
      onOpenChange={(open) => {
        if (!open) close();
      }}
    >
      {project && (
        <DialogContent
          onCloseAutoFocus={(event) => {
            event.preventDefault();
            if (toEditor.current) {
              toEditor.current = false;
              return;
            }
            onClosed?.();
          }}
          className="flex h-[min(46rem,88vh)] flex-col gap-0 p-0 sm:max-w-4xl"
        >
          <DialogHeader className="border-b border-border px-6 py-4">
            <DialogTitle>{t("projects.worktrees.settings.title")}</DialogTitle>
            <DialogDescription>{t("projects.worktrees.settings.dialogDescription", { project: project.name })}</DialogDescription>
          </DialogHeader>
          <DialogBoundary hasTitle>
            <SettingsPages
              key={project.id}
              pages={pages}
              project={project}
              context={context}
              onDone={close}
              onEditFile={(path) => {
                editFile(project.root, path);
              }}
            />
          </DialogBoundary>
        </DialogContent>
      )}
    </Dialog>
  );
}

