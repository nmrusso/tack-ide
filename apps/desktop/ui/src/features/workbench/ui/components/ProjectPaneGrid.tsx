import "dockview-react/dist/styles/dockview.css";
import { type DockviewApi, DockviewReact, type DockviewTheme, type IDockviewPanelProps } from "dockview-react";
import { useEffect, useLayoutEffect, useRef, useState, type ComponentType, type FunctionComponent, type RefObject } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectView } from "@/bindings";
import { EMPTY_PANEL, newPaneId, PartBoundary, paneGridResized, paneKinds, SESSION_PANEL, setPaneGridMeasure } from "@/features/layout";
import { openNewSessionDialog } from "@/features/sessions";
import { KeyHint } from "@/shared/shortcuts";
import { Button } from "@/shared/ui/atoms/button";
import { closeOverlay, openOverlay } from "@/shared/state/overlays";
import { EmptyPane } from "./EmptyPane";
import { handleWillDrop, registerGrid } from "../actions/paneGrid";
import { PaneHeader } from "./PaneHeader";
import { SessionPaneWithRequests } from "./SessionPaneWithRequests";

/** Dockview themed with the app's tokens (index.css, `.dockview-theme-app`). */
const THEME: DockviewTheme = { name: "app", className: "dockview-theme-app", colorScheme: "dark" };

/** `Pane`, kept from taking the other panes with it when it cannot be drawn. */
function contained(Pane: ComponentType<IDockviewPanelProps>): FunctionComponent<IDockviewPanelProps> {
  return function ContainedPane(props) {
    return (
      <PartBoundary part="pane" resetKeys={[props.params]}>
        <Pane {...props} />
      </PartBoundary>
    );
  };
}

/** What each kind of pane shows: sessions and empty panes, then every registered kind's (`@/layout`). */
function paneComponents(): Record<string, FunctionComponent<IDockviewPanelProps>> {
  const kinds = paneKinds().map((kind) => [kind.name, contained(kind.Pane)] as const);
  return { [SESSION_PANEL]: contained(SessionPaneWithRequests), [EMPTY_PANEL]: contained(EmptyPane), ...Object.fromEntries(kinds) };
}

/**
 * While a pane header is dragged, the drop zones are drawn over the panes: native previews hide
 * (they would cover them) until the pointer is released.
 */
function followPaneDrags(api: DockviewApi): () => void {
  const name = `pane-drag:${api.id}`;
  const end = () => {
    closeOverlay(name);
    window.removeEventListener("pointerup", end, true);
    window.removeEventListener("dragend", end, true);
  };
  const start = () => {
    openOverlay(name);
    window.addEventListener("pointerup", end, true);
    window.addEventListener("dragend", end, true);
  };
  const subscriptions = [api.onWillDragPanel(start), api.onWillDragGroup(start), api.onDidDrop(end)];
  return () => {
    for (const subscription of subscriptions) subscription.dispose();
    end();
  };
}

/**
 * The grid's box is the workbench's to measure: panes that size themselves to it (the preview) read
 * it through the layout handles, and follow its size changes. Registered before the panes' effects
 * run (a layout effect), so they find it on mount.
 */
function useGridMeasure(projectId: string, ref: RefObject<HTMLDivElement | null>): void {
  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) return;
    const stop = setPaneGridMeasure(projectId, () => element.getBoundingClientRect());
    const observer = new ResizeObserver(() => {
      paneGridResized(projectId);
    });
    observer.observe(element);
    return () => {
      observer.disconnect();
      stop();
    };
  }, [projectId, ref]);
}

/** No pane at all: the way to start a session. */
function NoPanes() {
  const { t } = useTranslation();
  return (
    <div className="flex h-full flex-col items-center justify-center gap-3 text-sm text-muted-foreground">
      <p>{t("workbench.main.empty")}</p>
      <Button
        variant="outline"
        size="sm"
        onClick={() => {
          openNewSessionDialog();
        }}
      >
        <span>{t("layout.sidebar.newSession")}</span>
        <KeyHint shortcut="session.new" />
      </Button>
    </div>
  );
}

/**
 * One project's split grid of panes (dockview), on screen while its project is the active one.
 * Pointer-driven drag and drop (the webview's HTML5 drag and drop is not relied on); no floating
 * groups, tab menus, dockview keyboard navigation (keys belong to the shortcut registry) or dockview
 * announcements (English-only strings).
 */
export function ProjectPaneGrid({ project, active }: { project: ProjectView; active: boolean }) {
  const { t } = useTranslation();
  const [api, setApi] = useState<DockviewApi | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  useGridMeasure(project.id, ref);
  // The kinds are registered before the workbench mounts (the composition root's).
  const [components] = useState(paneComponents);

  // Registered by an effect, not in `onReady`: dockview keeps its instance across an effect replay
  // (StrictMode, a re-parented tree) without calling `onReady` again, so the registration must be
  // made again whenever the cleanup ran.
  useEffect(() => (api ? registerGrid(project.id, project.root, api) : undefined), [api, project.id, project.root]);
  useEffect(() => (api ? followPaneDrags(api) : undefined), [api]);

  return (
    <div
      ref={ref}
      role="group"
      aria-label={t("workbench.panes.label")}
      data-project-grid={project.id}
      hidden={!active}
      className="absolute inset-0"
    >
      <DockviewReact
        theme={THEME}
        components={components}
        defaultTabComponent={PaneHeader}
        watermarkComponent={NoPanes}
        dndStrategy="pointer"
        disableFloatingGroups
        announcements={false}
        singleTabMode="fullwidth"
        groupIdGenerator={newPaneId}
        getTabContextMenuItems={() => []}
        onReady={(event) => {
          setApi(event.api);
        }}
        onWillDrop={(event) => {
          handleWillDrop(project.id, event);
        }}
      />
    </div>
  );
}
