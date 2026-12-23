import { useEffect, useState, type ComponentProps } from "react";
import { useTranslation } from "react-i18next";
import { useAgents } from "@/features/agents";
import { registerDiffPaneKind } from "@/features/changes";
import { OpenWithSystemDialog, registerDocumentPaneKind, useDocuments } from "@/features/documents";
import {
  DiscardChangesDialog,
  FileFinderDialog,
  openFileForLanguage,
  registerFilePaneKind,
  setEditorSlots,
} from "@/features/files";
import { InboxButton, InboxDialog, useInbox } from "@/features/inbox";
import { setLanguageFileOpener } from "@/features/language";
import { WelcomeScreen, useProjects, useProjectsStore } from "@/features/projects";
import { useResources } from "@/features/resources";
import { registerRunPaneKinds, RunningIndicator, RunningSection, RunSettingsPage, useRuns } from "@/features/runs";
import { UntestedCliIndicator, useProvidersStore } from "@/features/providers";
import { usePullRequests } from "@/features/pulls";
import {
  NewSessionDialog,
  RestoreSessionsDialog,
  activeSessionPort,
  focusActiveSession,
  showRestoredSessions,
  useSessions,
  useSessionsStore,
} from "@/features/sessions";
import { SessionSetDialogs, useSessionSets } from "@/features/session-sets";
import { UpdateNotice, useUpdatesEvents } from "@/features/updates";
import { useSessionActivity } from "@/features/session-status";
import {
  LanguagePicker,
  SettingsButton,
  SettingsDialog,
  useAppSettings,
  useAppSettingsStore,
} from "@/features/settings";
import {
  AppShell,
  PanelToggleButton,
  PartBoundary,
  restoreMaximizedPane,
  RightPanel,
  StatusBar,
  Toaster,
  useInterfaceSizeShortcuts,
} from "@/features/layout";
import { pingBackend } from "@/shared/adapters/backend";
import { useShortcutDispatcher } from "@/shared/shortcuts";
import {
  StorageFailedScreen,
  StorageReadOnlyBanner,
  isStorageReady,
  useStorageStatus,
  useStorageStore,
} from "@/features/storage";
import { useTerminalAppearance, useTerminalCopyShortcut } from "@/features/terminals";
import { ArtifactsSettingsPage, PlansIndexDialog, useWorkflowProgress } from "@/features/workflows";
import {
  activeContext,
  ActiveSessionStatus,
  CHANGES_SLOTS,
  CommandPalette,
  EDITOR_SLOTS,
  followWorkContext,
  ProjectSettingsDialog,
  registerSavedPaneLayouts,
  RIGHT_PANEL_TABS,
  SessionSidebar,
  SessionWorkspace,
  ShortcutSheet,
  useActiveRoot,
  type ProjectSettingsPages,
  type SessionSidebarSlots,
} from "@/features/workbench";
import { StartOverButton } from "./StartOverButton";

/**
 * The kinds of pane other features show in the center grid (TECHNICAL.md §5, Layout), registered
 * once before the workbench mounts, with what the workbench puts in their slots (the editor's
 * assistant, gutter and conflict diff; the diff's reviews). `Esc` in a file with nothing pending (or in
 * a document) restores a maximized pane, else gives the keyboard back to the terminal.
 */
const backToTerminal = {
  onEscape: () => {
    if (!restoreMaximizedPane()) focusActiveSession();
  },
};
registerFilePaneKind(backToTerminal);
registerDocumentPaneKind(backToTerminal);
setEditorSlots(EDITOR_SLOTS);
registerDiffPaneKind(CHANGES_SLOTS);
registerRunPaneKinds();
// The projects' saved arrangements answer the layout ports while no grid is up.
registerSavedPaneLayouts();

/** What the runs feature shows in the sessions sidebar: every live run, and a mark on running rows. */
const SIDEBAR_SLOTS: SessionSidebarSlots = { aboveProjects: <RunningSection />, RowMark: RunningIndicator };

/** What workflows and runs bring to Project settings: its Artifacts and Run pages. */
const PROJECT_SETTINGS_PAGES: ProjectSettingsPages = { artifacts: ArtifactsSettingsPage, run: RunSettingsPage };

type BackendStatus = { kind: "pending" } | { kind: "ok"; reply: string } | { kind: "unavailable" };

/** Pings the backend once on mount. */
function useBackendStatus(): BackendStatus {
  const [status, setStatus] = useState<BackendStatus>({ kind: "pending" });
  useEffect(() => {
    let active = true;
    pingBackend().then(
      (reply) => {
        if (active) setStatus({ kind: "ok", reply });
      },
      () => {
        if (active) setStatus({ kind: "unavailable" });
      },
    );
    return () => {
      active = false;
    };
  }, []);
  return status;
}

/** The status bar, with the backend's state (its ping reply) before the end controls. */
function StatusBarWithBackend(props: Omit<ComponentProps<typeof StatusBar>, "status">) {
  const { t } = useTranslation();
  const backend = useBackendStatus();
  const status =
    backend.kind === "ok"
      ? t("layout.statusBar.backend", { reply: backend.reply })
      : backend.kind === "unavailable"
        ? t("layout.statusBar.backendUnavailable")
        : undefined;
  return <StatusBar {...props} status={status} />;
}

/** The file finder, searching where the files tree is rooted (the active session's folder). */
function ActiveFileFinder() {
  return <FileFinderDialog root={useActiveRoot()} />;
}

/** Go to definition opens files under the active session's folder when the editor's does not hold them. */
function useLanguageFileOpener(): void {
  useEffect(() => {
    setLanguageFileOpener((path) => openFileForLanguage(path, activeContext()?.cwd ?? null));
    return () => {
      setLanguageFileOpener(null);
    };
  }, []);
}

export function App() {
  useShortcutDispatcher();
  useProjects();
  useSessions();
  useUpdatesEvents();
  useSessionSets();
  useSessionActivity(activeSessionPort);
  useAgents();
  useDocuments();
  usePullRequests();
  useRuns();
  // Ctrl+Shift+C copies the selection of the terminal that has the keyboard.
  useTerminalCopyShortcut();
  // Zoom in, Zoom out and Reset zoom: the interface size.
  useInterfaceSizeShortcuts();
  useInbox();
  useWorkflowProgress();
  useLanguageFileOpener();
  // The panels follow the active session's moves; a closed session's file tree is forgotten.
  useEffect(() => followWorkContext(), []);
  useAppSettings();
  // The Resources button's background total and its popover's samples.
  useResources();
  // Every terminal follows Settings → Terminal live.
  useTerminalAppearance(useAppSettingsStore((s) => s.settings?.terminal ?? null));
  const storage = useStorageStatus();
  const storageReady = useStorageStore(isStorageReady);
  const hasProjects = useProjectsStore((s) => s.projects.length > 0);
  // The right panel's dock is arranged per project (saved under its root).
  const activeProjectRoot = useProjectsStore((s) => s.projects.find((p) => p.id === s.activeProjectId)?.root ?? null);
  const hasActiveSession = useSessionsStore((s) => s.activeId !== null);
  const providers = useProvidersStore((s) => s.providers);

  // Nothing shows until the database startup is known; a failed one shows only its screen.
  if (!storage.loaded) return <div className="h-full bg-background" />;
  if (storage.blocking) return <StorageFailedScreen />;

  return (
    <div className="flex h-full flex-col">
      <PartBoundary part="part">
        <StorageReadOnlyBanner />
      </PartBoundary>
      <PartBoundary part="part">
        <UpdateNotice onClosed={focusActiveSession} />
      </PartBoundary>
      <div className="min-h-0 flex-1">
        <AppShell
          // Hiding a side panel that had the keyboard gives it back to the active session.
          onFocusLost={focusActiveSession}
          sidebar={
            <PartBoundary part="panel">
              <SessionSidebar slots={SIDEBAR_SLOTS} />
            </PartBoundary>
          }
          // Terminals, editors, Markdown and diffs are all panes of the project's grid.
          main={<PartBoundary part="pane">{hasProjects ? <SessionWorkspace /> : <WelcomeScreen />}</PartBoundary>}
          rightPanel={
            <PartBoundary
              part="panel"
              resetKeys={[activeProjectRoot]}
              wayBack={(retry) => <StartOverButton size="xs" onRetry={retry} />}
            >
              <RightPanel layoutKey={activeProjectRoot} tabs={RIGHT_PANEL_TABS} />
            </PartBoundary>
          }
          statusBar={
            <PartBoundary part="part">
              <StatusBarWithBackend
                session={hasActiveSession ? <ActiveSessionStatus /> : undefined}
                start={<PanelToggleButton side="left" />}
                end={
                  <>
                    <InboxButton />
                    <UntestedCliIndicator providers={providers} onClosed={focusActiveSession} />
                    <LanguagePicker />
                    <SettingsButton />
                    <PanelToggleButton side="right" />
                  </>
                }
              />
            </PartBoundary>
          }
        />
      </div>
      <PartBoundary part="floating">
        <NewSessionDialog />
      </PartBoundary>
      {/* Session sets: save, restore over open sessions, rename, delete. */}
      <PartBoundary part="floating">
        <SessionSetDialogs />
      </PartBoundary>
      <PartBoundary part="floating">
        <ProjectSettingsDialog pages={PROJECT_SETTINGS_PAGES} onClosed={focusActiveSession} />
      </PartBoundary>
      <PartBoundary part="floating">
        <ActiveFileFinder />
      </PartBoundary>
      <PartBoundary part="floating">
        <DiscardChangesDialog />
      </PartBoundary>
      <PartBoundary part="floating">
        <OpenWithSystemDialog />
      </PartBoundary>
      {/* Inbox (Ctrl+Shift+A): every request waiting for the user. */}
      <PartBoundary part="floating">
        <InboxDialog />
      </PartBoundary>
      {/* Plans index (Ctrl+Shift+L). */}
      <PartBoundary part="floating">
        <PlansIndexDialog />
      </PartBoundary>
      {/* Settings (Ctrl+Shift+,), the palette (Ctrl+Shift+K) and the shortcut sheet (F1). */}
      <PartBoundary part="floating">
        <SettingsDialog onClosed={focusActiveSession} />
      </PartBoundary>
      <PartBoundary part="floating">
        <CommandPalette />
      </PartBoundary>
      <PartBoundary part="floating">
        <ShortcutSheet onClosed={focusActiveSession} />
      </PartBoundary>
      <PartBoundary part="floating">
        <Toaster />
      </PartBoundary>
      {/* Restoring and discarding save, so the dialog needs a writable database. */}
      {storageReady && (
        <PartBoundary part="floating">
          <RestoreSessionsDialog
            onFinished={(restored) => {
              void showRestoredSessions(restored);
            }}
          />
        </PartBoundary>
      )}
    </div>
  );
}
