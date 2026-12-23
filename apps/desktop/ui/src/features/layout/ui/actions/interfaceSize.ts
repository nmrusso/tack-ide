import { setWebviewZoom } from "@/shared/adapters/webviewZoom";
import { onWindowMonitorChange, readWindowMonitor } from "@/shared/adapters/windowMonitor";
import { automaticSize, NORMAL_SIZE, steppedSize, type InterfacePercent } from "../../domain/interfaceSize";
import { followSavedAppearance, useAppearanceStore } from "../stores/appearanceStore";
import { useInterfaceSizeStore } from "../stores/interfaceSizeStore";

/**
 * The interface size (TECHNICAL.md §3.5 Settings): the webview's own zoom, the user's choice or, on
 * Automatic, what suits the monitor the window is on. Every window of the app follows it by itself.
 */

/** A window being dragged settles for this long before its monitor is read again. */
const MONITOR_DEBOUNCE_MS = 250;

function warn(action: string): (error: unknown) => void {
  return (error) => {
    console.warn(`interface size: cannot ${action}`, error);
  };
}

/** The size this window should have now. */
function wantedSize(): InterfacePercent {
  const { interfaceSize } = useAppearanceStore.getState();
  return interfaceSize === "auto" ? useInterfaceSizeStore.getState().automatic : interfaceSize;
}

/** Zooms are applied one at a time, so the last one asked for is the one that stays. */
let applying: Promise<void> = Promise.resolve();
/** The size the webview was given; `null` until this page gives it one (a reloaded page finds the old one's). */
let given: InterfacePercent | null = null;

/** Gives the webview the size it should have by then (nothing to do when it already has it). */
function apply(): Promise<void> {
  applying = applying.then(async () => {
    const percent = wantedSize();
    if (percent === given) return;
    try {
      await setWebviewZoom(percent / 100);
      given = percent;
      useInterfaceSizeStore.setState({ shown: percent });
    } catch (error) {
      warn("zoom the window")(error);
    }
  });
  return applying;
}

/** Reads the window's monitor for Automatic; one that cannot be read keeps the size it had. */
async function readAutomatic(): Promise<void> {
  try {
    useInterfaceSizeStore.setState({ automatic: automaticSize(await readWindowMonitor()) });
  } catch (error) {
    warn("read the monitor")(error);
  }
}

/**
 * Shows this window at its interface size, resolving once it does (before the first render: nothing
 * shows at another size first), and keeps it there: a new choice, made here or in the app's other
 * window, and on Automatic another monitor. Resolves to the function that stops.
 */
export async function followInterfaceSize(): Promise<() => void> {
  given = null;
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const stops = [
    followSavedAppearance(),
    useAppearanceStore.subscribe(() => void apply()),
    useInterfaceSizeStore.subscribe((state, previous) => {
      if (state.automatic !== previous.automatic) void apply();
    }),
  ];
  const listening = onWindowMonitorChange(() => {
    clearTimeout(timer);
    if (!stopped) timer = setTimeout(() => void readAutomatic(), MONITOR_DEBOUNCE_MS);
  });
  listening.catch(warn("follow the monitor"));
  await readAutomatic();
  await apply();
  return () => {
    stopped = true;
    clearTimeout(timer);
    for (const stop of stops) stop();
    listening.then(
      (unlisten) => {
        unlisten();
      },
      () => undefined,
    );
  };
}

/** One step bigger (`1`) or smaller (`-1`) than what is on screen, Automatic included. */
export function zoomInterface(step: 1 | -1): void {
  useAppearanceStore.getState().setInterfaceSize(steppedSize(wantedSize(), step));
}

/** Back to 100 %. */
export function resetInterfaceZoom(): void {
  useAppearanceStore.getState().setInterfaceSize(NORMAL_SIZE);
}
