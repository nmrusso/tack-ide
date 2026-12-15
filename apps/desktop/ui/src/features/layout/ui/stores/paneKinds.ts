import type { IDockviewPanelProps } from "dockview-react";
import type { ComponentType, ReactNode } from "react";

/**
 * The kinds of pane the center grid shows besides sessions (TECHNICAL.md §5, Layout): an open file,
 * the diff, a run's terminal, the preview… Each feature registers its own — what the pane shows,
 * its header, where it opens and what happens when it goes — and opens its panes through the ports
 * (`paneHost.ts`); the workbench draws them and knows none of them. The composition root registers
 * them once, before the workbench mounts.
 *
 * Every registered kind is a document: it never hosts a session, it is not restored with the saved
 * arrangement, and a session never shows in its place.
 */

/** Where a kind's pane opens when it is not shown yet. */
export type PanePlacement =
  /** Beside the focused pane of the shown project's grid, in a reusable document's place if there is one. */
  | { readonly as: "document" }
  /**
   * In a project's grid: in the place of a pane of the same kind when `reuseSameKind`, else splitting
   * the focused terminal pane towards `direction`.
   */
  | { readonly as: "tool"; readonly direction: "right" | "below"; readonly reuseSameKind: boolean };

/** What the frame of a pane header shows around a kind's title (the workbench draws close and maximize). */
export interface PaneHeaderFrameProps {
  /** What the header names (it takes what room the actions leave, and truncates). */
  readonly title: ReactNode;
  /** The kind's own actions, before maximize and close. */
  readonly actions?: ReactNode;
  /** What closing does, when it is more than closing the pane ("Close app.ts", "Close the diff"). */
  readonly closeLabel?: string;
  /** The pane's name in the default close label ("Close the pane of …"). */
  readonly closeName?: string | null;
  /** The maximize button's words, when the kind has its own. */
  readonly maximizeLabels?: { readonly maximize: string; readonly restore: string };
}

/** What a kind's header is given: its panel, and the frame to draw itself in. */
/** What a pane is given (the grid's panel params): an object, whatever its kind's shape. */
export type PaneParams = Record<string, unknown>;

export interface PaneHeaderProps<Params extends object = PaneParams> {
  readonly panelId: string;
  readonly params: Params;
  readonly Frame: ComponentType<PaneHeaderFrameProps>;
}

export interface PaneKind<Params extends object = PaneParams> {
  /** The kind's name: its panes' component in the grid. Unique; registering a name again replaces it. */
  readonly name: string;
  /** Whether a panel id is one of this kind's panes (`file:<path>`, `run:<id>`…). */
  readonly owns: (panelId: string) => boolean;
  readonly placement: PanePlacement;
  /** What the pane shows (the grid's panel props: its `params`, its `api`). */
  readonly Pane: ComponentType<IDockviewPanelProps<Params & PaneParams>>;
  /** The pane's header: its title and actions, in the given frame. */
  readonly Header: ComponentType<PaneHeaderProps<Params>>;
  /** The pane's title when it opens, if known then (its content may set it later). */
  readonly title?: (panelId: string, params: Params) => string;
  /** Whether another document may take this pane's place (the diff; a file without unsaved changes). */
  readonly reusable?: (panelId: string) => boolean;
  /** Its pane went because another took its place: let go of what it showed. */
  readonly release?: (panelId: string) => void;
  /** The user closes the pane: the kind closes what it shows, and its pane follows. Without it the pane just goes. */
  readonly close?: (panelId: string) => void;
  /**
   * The pane takes the keyboard, when its kind's state says where (a file's editor, a run's terminal).
   * A pane whose content holds the place itself registers it instead (`usePaneFocus`).
   */
  readonly focus?: (panelId: string) => void;
  /** While the grid is up: keeps the kind's panes in step with its own state, through the ports. Returns the stop. */
  readonly follow?: () => () => void;
}

const kinds = new Map<string, PaneKind>();

/** Registers a kind of pane (replacing one of the same name). Returns the function that removes it. */
export function registerPaneKind<Params extends object>(kind: PaneKind<Params>): () => void {
  // The grid hands each kind only its own panels' params: the registry forgets their type.
  const stored = kind as unknown as PaneKind;
  kinds.set(kind.name, stored);
  return () => {
    if (kinds.get(kind.name) === stored) kinds.delete(kind.name);
  };
}

/** The kind registered under `name` (a panel's component), if any. */
export function paneKindNamed(name: string): PaneKind | undefined {
  return kinds.get(name);
}

/** The kind a panel id belongs to, if any (`undefined`: a session's or an empty pane's). */
export function paneKindOf(panelId: string): PaneKind | undefined {
  for (const kind of kinds.values()) if (kind.owns(panelId)) return kind;
  return undefined;
}

/** Every registered kind, in registration order. */
export function paneKinds(): readonly PaneKind[] {
  return [...kinds.values()];
}
