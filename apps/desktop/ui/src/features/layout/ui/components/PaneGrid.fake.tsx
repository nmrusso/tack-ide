import type { IDockviewPanelProps } from "dockview-react";
import { useLayoutEffect, useMemo, useRef, useSyncExternalStore, type ComponentType } from "react";
import { paneGridResized, setPaneGridMeasure } from "../stores/paneHandles";
import {
  fakePaneGridVersion,
  fakePanels,
  fakePaneTitles,
  panelApi,
  showFakeSessions,
  subscribeFakePaneGrid,
  type FakePanel,
} from "../stores/paneHost.fake";
import { paneKindOf, type PaneHeaderFrameProps } from "../stores/paneKinds";

/** A header frame: the kind's title and actions (the workbench adds close and maximize). */
function Frame({ title, actions }: PaneHeaderFrameProps) {
  return (
    <div data-pane-header="">
      {title}
      {actions}
    </div>
  );
}

function FakePane({ panel }: { panel: FakePanel }) {
  const kind = paneKindOf(panel.panelId);
  const props = useMemo(
    () => ({ api: panel.api, params: panel.params, containerApi: {} }) as unknown as IDockviewPanelProps,
    [panel],
  );
  if (!kind) return null;
  const { Header, Pane } = kind;
  return (
    <section role="region" aria-label={fakePaneTitles.get(panel.panelId) ?? panel.panelId} data-panel-id={panel.panelId}>
      <Header panelId={panel.panelId} params={panel.params as never} Frame={Frame} />
      <Pane {...props} />
    </section>
  );
}

function FakeSessionPane({ sessionId, Pane }: { sessionId: string; Pane: ComponentType<IDockviewPanelProps> }) {
  const props = useMemo(
    () => ({ api: panelApi(sessionId), params: {}, containerApi: {} }) as unknown as IDockviewPanelProps,
    [sessionId],
  );
  return (
    <section role="region" aria-label={fakePaneTitles.get(sessionId) ?? sessionId} data-panel-id={sessionId}>
      <Pane {...props} />
    </section>
  );
}

/**
 * A project's fake grid: `sessions` shown first (each in `SessionPane`, as the workbench shows them),
 * then the panes opened through `openPane`. Measured as the real grid is (`data-project-grid`, its
 * box; a `ResizeObserver` says when it changed).
 */
export function FakePaneGrid({
  projectId,
  sessions = [],
  SessionPane,
}: {
  projectId: string;
  sessions?: readonly string[];
  SessionPane?: ComponentType<IDockviewPanelProps>;
}) {
  useSyncExternalStore(subscribeFakePaneGrid, fakePaneGridVersion);
  const grid = useRef<HTMLDivElement>(null);
  const shownSessions = SessionPane ? sessions : [];
  const sessionsKey = shownSessions.join("\n");

  useLayoutEffect(() => {
    showFakeSessions(projectId, sessionsKey === "" ? [] : sessionsKey.split("\n"));
    return () => {
      showFakeSessions(projectId, null);
    };
  }, [projectId, sessionsKey]);

  useLayoutEffect(() => {
    const element = grid.current;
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
  }, [projectId]);

  return (
    <div ref={grid} data-project-grid={projectId}>
      {SessionPane && shownSessions.map((sessionId) => <FakeSessionPane key={sessionId} sessionId={sessionId} Pane={SessionPane} />)}
      {fakePanels()
        .filter((panel) => panel.projectId === projectId)
        .map((panel) => (
          <FakePane key={panel.panelId} panel={panel} />
        ))}
    </div>
  );
}
