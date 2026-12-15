/**
 * The ports of the center pane grid (TECHNICAL.md §5, Layout): what other features ask of it — open
 * or remove a pane, follow a renamed file, save or apply a project's arrangement, drop a dragged
 * session — without knowing the workbench that implements them. The workbench registers its grid
 * while it is mounted (`setPaneHost`); until then every port does nothing and answers "nothing shown",
 * except a project's arrangement, which is read from and saved to where the workbench keeps it
 * (`setSavedPaneLayouts`).
 *
 * Panel ids name what a pane shows: a session's id, an empty pane's placeholder (`paneIds.ts`), or a
 * registered kind's panel (`paneKinds.ts`), which says where it opens.
 */

/** Where a dragged session lands on a pane: its middle (replace) or one of its edges (split). */
export type DropZone = "center" | "left" | "right" | "top" | "bottom";

export interface OpenPaneOptions {
  /** What the pane is given (its kind's params); it keeps them when it moves. */
  readonly params?: unknown;
  /** The project whose grid shows a tool pane (default: the shown project). Documents show in the shown project's grid. */
  readonly projectId?: string;
  /** Its pane becomes the focused one (the keyboard goes there); otherwise the focused pane stays. */
  readonly focus?: boolean;
}

/** What one pane of a project's grid shows (`sessionId` `null`: no session, an empty pane or a document). */
export interface PaneContent {
  readonly paneId: string;
  readonly sessionId: string | null;
}

/** A pane under a point of the screen: its box, and which part of it the point is over. */
export interface PaneAtPoint {
  readonly paneId: string;
  readonly rect: DOMRect;
  readonly zone: DropZone;
}

/** What the pane grid does for the other features (implemented by the workbench). */
export interface PaneHost {
  /** Shows the panel: focuses it where it is (when `focus`), else opens it where its kind says. */
  readonly open: (panelId: string, options: OpenPaneOptions) => void;
  /** The panel's pane goes, in every grid (the grid shrinks, or keeps one empty pane). */
  readonly remove: (panelId: string) => void;
  /** The panel's pane shows `to` instead, with `params` (a renamed file). */
  readonly rename: (from: string, to: string, params: unknown) => void;
  /** Whether the panel shows in `projectId`'s grid, or in any grid when `null`. */
  readonly isShown: (panelId: string, projectId: string | null) => boolean;
  /** Every panel shown in any grid. */
  readonly panelIds: () => readonly string[];
  /** A project's arrangement as text (`"null"` when there is none). */
  readonly layoutJson: (projectId: string) => string;
  /** Arranges a project's panes as `layout` says; the session of the pane it focuses, if any. */
  readonly applyLayout: (projectId: string, layout: unknown) => string | null;
  /** The pane of the shown project under a point of the screen. */
  readonly paneAt: (x: number, y: number) => PaneAtPoint | null;
  /** A session dropped on a pane (`zone`: replace or split); whether the grid took it. */
  readonly dropSession: (sessionId: string, paneId: string, zone: DropZone) => boolean;
  /** What each pane of a project's grid shows, in the grid's order. */
  readonly contents: (projectId: string) => PaneContent[];
  /** The minimum size the grid keeps for the pane that shows a panel, if shown. */
  readonly minimumSize: (projectId: string, panelId: string) => PaneSize | null;
  /**
   * Keeps a minimum size for the pane that shows a panel in a project's grid, wherever it moves
   * (`null`: the grid's own minimum again).
   */
  readonly keepMinimumSize: (projectId: string, panelId: string, size: PaneSize | null) => void;
}

/** A pane's size in pixels. */
export interface PaneSize {
  readonly width: number;
  readonly height: number;
}

/** Where the projects' arrangements are kept while no grid is up (implemented by the workbench). */
export type SavedPaneLayouts = Pick<PaneHost, "layoutJson" | "applyLayout">;

let host: PaneHost | null = null;
let savedLayouts: SavedPaneLayouts | null = null;

/** The workbench registers its grid while mounted. Returns the function that unregisters it. */
export function setPaneHost(next: PaneHost): () => void {
  host = next;
  return () => {
    if (host === next) host = null;
  };
}

/**
 * The workbench says where the projects' arrangements are kept, for the layout ports to read and save
 * them while no grid is up. Returns the function that unregisters it.
 */
export function setSavedPaneLayouts(next: SavedPaneLayouts): () => void {
  savedLayouts = next;
  return () => {
    if (savedLayouts === next) savedLayouts = null;
  };
}

/** Shows a panel (a registered kind's): see `PaneHost.open`. */
export function openPane(panelId: string, options: OpenPaneOptions = {}): void {
  host?.open(panelId, options);
}

/** A panel's pane goes, in every grid. */
export function removePane(panelId: string): void {
  host?.remove(panelId);
}

/** A panel's pane shows `to` instead (a renamed file keeps its place). */
export function renamePane(from: string, to: string, params: unknown): void {
  host?.rename(from, to, params);
}

/** Whether a panel shows in a project's grid (any grid when `projectId` is `null`). */
export function isPaneShown(panelId: string, projectId: string | null = null): boolean {
  return host?.isShown(panelId, projectId) ?? false;
}

/** Every panel shown now, in any grid. */
export function shownPanels(): readonly string[] {
  return host?.panelIds() ?? [];
}

/**
 * A project's pane arrangement as text: what a session set saves (the saved one while no grid is up;
 * `"null"` when there is none).
 */
export function paneLayoutJson(projectId: string): string {
  return (host ?? savedLayouts)?.layoutJson(projectId) ?? "null";
}

/**
 * Arranges a project's panes as `layout` says (a restored session set); the session it focuses, if
 * any. While no grid is up the layout is saved for the project.
 */
export function applyPaneLayout(projectId: string, layout: unknown): string | null {
  return (host ?? savedLayouts)?.applyLayout(projectId, layout) ?? null;
}

/** The pane of the shown project under a point of the screen, with the drop zone the point is in. */
export function paneAtPoint(x: number, y: number): PaneAtPoint | null {
  return host?.paneAt(x, y) ?? null;
}

/** Drops a session on a pane (a sidebar drag); whether the grid took it. */
export function dropSessionInPane(sessionId: string, paneId: string, zone: DropZone): boolean {
  return host?.dropSession(sessionId, paneId, zone) ?? false;
}

/** The pane showing a panel in a project's grid keeps at least `size` (`null`: the grid's own minimum). */
export function setPaneMinimumSize(projectId: string, panelId: string, size: PaneSize | null): void {
  host?.keepMinimumSize(projectId, panelId, size);
}

/** What each pane of a project's grid shows (tests). */
export function paneContents(projectId: string): PaneContent[] {
  return host?.contents(projectId) ?? [];
}

/** The minimum size kept for the pane that shows a panel (tests). */
export function paneMinimumSize(projectId: string, panelId: string): PaneSize | null {
  return host?.minimumSize(projectId, panelId) ?? null;
}
