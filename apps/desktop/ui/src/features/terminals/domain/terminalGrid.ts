/** A terminal's size in character cells. */
export interface TerminalGrid {
  cols: number;
  rows: number;
}

/** The backend accepts 1…1000 for cols and rows. */
const MAX_GRID = 1000;

/** The grid a terminal starts with when nothing better is known. */
export const DEFAULT_GRID: Readonly<TerminalGrid> = { cols: 80, rows: 24 };

/** One dimension of a grid, as the backend accepts it: a whole number from 1 to 1000. */
export function clampGrid(value: number): number {
  return Math.min(MAX_GRID, Math.max(1, Math.floor(value) || 1));
}
