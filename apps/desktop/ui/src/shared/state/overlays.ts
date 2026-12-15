import { useEffect, useLayoutEffect } from "react";
import { create } from "zustand";
import { omitKey } from "@/shared/lib/records";

/**
 * What of the app is drawn over the panes right now: menus, dialogs, the palette, popovers (each a
 * portal on `<body>`), toasts, a pane or session being dragged. Native views laid over a pane (the
 * run preview, TECHNICAL.md §3.5 Preview) are always above the app's DOM, so they hide while any of
 * these is open over them.
 *
 * An overlay is open under a name; it may name the element it covers, so a native view it does
 * not cross can stay (toasts in a corner). One with no element is taken to cover everything.
 */
interface OverlaysState {
  /** Open overlays by name, with the element each covers (`null`: everything). */
  open: Readonly<Record<string, Element | null>>;
  /**
   * The dialogs open now that hold the keyboard (the palette, the file finder, settings, a form, an
   * inline rename), by name: whoever would hand the keyboard back to a terminal asks first
   * (`isDialogOpen`). Native views do not look here: the portals overlay already covers them.
   */
  dialogs: readonly string[];
}

export const useOverlaysStore = create<OverlaysState>()(() => ({ open: {}, dialogs: [] }));

/** Opens (or updates) an overlay. */
export function openOverlay(name: string, element: Element | null = null): void {
  useOverlaysStore.setState((state) =>
    state.open[name] === element && name in state.open ? state : { open: { ...state.open, [name]: element } },
  );
}

export function closeOverlay(name: string): void {
  useOverlaysStore.setState((state) =>
    name in state.open ? { open: omitKey(state.open, name) } : state,
  );
}

/** Keeps the overlay `name` open while mounted and `active`. */
export function useOverlay(name: string, active: boolean, element: Element | null = null): void {
  useEffect(() => {
    if (!active) return;
    openOverlay(name, element);
    return () => {
      closeOverlay(name);
    };
  }, [name, active, element]);
}

/**
 * Keeps the dialog `name` registered as holding the keyboard while mounted and `open`. Registered in
 * the layout phase, so it is known before any menu closing in the same update gives the keyboard away.
 */
export function useDialogOverlay(name: string, open: boolean): void {
  useLayoutEffect(() => {
    if (!open) return;
    useOverlaysStore.setState((state) => (state.dialogs.includes(name) ? state : { dialogs: [...state.dialogs, name] }));
    return () => {
      useOverlaysStore.setState((state) =>
        state.dialogs.includes(name) ? { dialogs: state.dialogs.filter((dialog) => dialog !== name) } : state,
      );
    };
  }, [name, open]);
}

/** Whether a dialog holds the keyboard now (see `useDialogOverlay`). */
export function isDialogOpen(): boolean {
  return useOverlaysStore.getState().dialogs.length > 0;
}

const OVERLAY_ROLES: ReadonlySet<string> = new Set(["dialog", "alertdialog", "menu", "listbox"]);

/**
 * A `<body>` child that is an overlay: a Radix popper (menus, popovers, selects), a dialog (the
 * palette too) or a dialog's backdrop (Radix marks its parts with `data-state`).
 */
function isPortal(element: Element): boolean {
  if (element instanceof HTMLElement && element.hidden) return false;
  return (
    element.hasAttribute("data-radix-popper-content-wrapper") ||
    OVERLAY_ROLES.has(element.getAttribute("role") ?? "") ||
    element.hasAttribute("data-state")
  );
}

const PORTALS = "portals";

/**
 * Watches `<body>` for portals (Radix menus, dialogs, popovers, selects and the palette all mount
 * there): the `portals` overlay is open while one is. Returns the function that stops watching.
 */
export function watchPortals(body: HTMLElement = document.body): () => void {
  const check = () => {
    const portal = [...body.children].some(isPortal);
    if (portal) openOverlay(PORTALS);
    else closeOverlay(PORTALS);
  };
  const observer = new MutationObserver(check);
  observer.observe(body, { childList: true });
  check();
  return () => {
    observer.disconnect();
    closeOverlay(PORTALS);
  };
}
