import { useShortcutHandler } from "@/shared/shortcuts";
import { resetInterfaceZoom, zoomInterface } from "../actions/interfaceSize";

/** Zoom in, Zoom out and Reset zoom, from their keys or the palette. Mount once, at the app's root. */
export function useInterfaceSizeShortcuts(): void {
  useShortcutHandler("view.zoomIn", () => {
    zoomInterface(1);
  });
  useShortcutHandler("view.zoomOut", () => {
    zoomInterface(-1);
  });
  useShortcutHandler("view.zoomReset", resetInterfaceZoom);
}
