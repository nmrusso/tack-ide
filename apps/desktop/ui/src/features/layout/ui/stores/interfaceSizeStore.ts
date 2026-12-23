import { create } from "zustand";
import { NORMAL_SIZE, type InterfacePercent } from "../../domain/interfaceSize";

interface InterfaceSizeState {
  /** The size that suits the window's monitor: what Automatic stands for. */
  automatic: InterfacePercent;
  /** The size this window shows at now (the webview has taken it). */
  shown: InterfacePercent;
}

/** This window's interface size as it is on screen; what the user chose is an Appearance preference. */
export const useInterfaceSizeStore = create<InterfaceSizeState>()(() => ({ automatic: NORMAL_SIZE, shown: NORMAL_SIZE }));

/** How many window pixels a CSS pixel takes now: for what is placed in the window from outside the page. */
export const interfaceScale = (state: InterfaceSizeState): number => state.shown / 100;
