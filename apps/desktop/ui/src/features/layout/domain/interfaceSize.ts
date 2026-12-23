/**
 * The interface size (TECHNICAL.md §3.5 Settings): the zoom of everything a window shows, in percent.
 * The user picks one, or leaves it automatic: then it makes up for a large monitor the system does
 * not scale.
 */

/** The sizes offered, and the steps of Zoom in and Zoom out. */
export const INTERFACE_SIZES = [80, 90, 100, 110, 125, 150, 175, 200] as const;

export type InterfacePercent = (typeof INTERFACE_SIZES)[number];

/** What the user chose: a size, or the one that suits the window's monitor. */
export type InterfaceSize = "auto" | InterfacePercent;

/** The size with no zoom: what Reset zoom gives, and what a damaged saved size reads as. */
export const NORMAL_SIZE: InterfacePercent = 100;

/** The monitor a window is on, in its own pixels. */
export interface MonitorSize {
  height: number;
  /** How much the system already enlarges what it shows there (2 on a HiDPI laptop). */
  scaleFactor: number;
}

/** The automatic size from each usable height up, the tallest first. */
const AUTOMATIC: readonly { from: number; percent: InterfacePercent }[] = [
  { from: 2000, percent: 150 },
  { from: 1400, percent: 125 },
];

/**
 * The size that suits `monitor` (`null`: unknown). It goes by the height left once the system's own
 * scaling is taken out, so a scaled HiDPI screen counts once and an ultra-wide one is not a bigger one.
 */
export function automaticSize(monitor: MonitorSize | null): InterfacePercent {
  if (!monitor || !(monitor.scaleFactor > 0)) return NORMAL_SIZE;
  const height = monitor.height / monitor.scaleFactor;
  return AUTOMATIC.find(({ from }) => height >= from)?.percent ?? NORMAL_SIZE;
}

/** A saved size: automatic when none was saved, `NORMAL_SIZE` when it is not one of the sizes. */
export function parseInterfaceSize(saved: unknown): InterfaceSize {
  if (saved === undefined || saved === "auto") return "auto";
  return INTERFACE_SIZES.find((percent) => percent === saved) ?? NORMAL_SIZE;
}

/** The size one step bigger (`1`) or smaller (`-1`) than `percent`; the same one at the end. */
export function steppedSize(percent: InterfacePercent, step: 1 | -1): InterfacePercent {
  return INTERFACE_SIZES[INTERFACE_SIZES.indexOf(percent) + step] ?? percent;
}
