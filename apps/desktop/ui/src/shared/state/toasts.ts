import { create } from "zustand";

/** What a toast offers to do about it ("Undo"); the toast goes once it is pressed. */
export interface ToastAction {
  /** Already in the user's language. */
  label: string;
  run: () => void;
}

/** A short message in the corner of the window; `warning` for something the user should know. */
export interface Toast {
  id: number;
  tone: "info" | "warning";
  /** Already in the user's language. */
  message: string;
  action?: ToastAction;
}

interface ToastsState {
  toasts: readonly Toast[];
  /** Shows a toast (it goes after `TOAST_DURATION_MS`, or when dismissed). Returns its id. */
  show: (message: string, tone: Toast["tone"], action?: ToastAction) => number;
  dismiss: (id: number) => void;
}

/** How long a toast stays before it goes on its own. */
const TOAST_DURATION_MS = 10_000;

export const useToastsStore = create<ToastsState>()((set, get) => {
  /** Ids only grow, so a timer left from before a reset dismisses nothing shown now. */
  let nextId = 0;
  const timers = new Map<number, ReturnType<typeof setTimeout>>();
  return {
    toasts: [],
    show: (message, tone, action) => {
      nextId += 1;
      const id = nextId;
      set((state) => ({ toasts: [...state.toasts, { id, tone, message, ...(action ? { action } : {}) }] }));
      timers.set(
        id,
        setTimeout(() => {
          get().dismiss(id);
        }, TOAST_DURATION_MS),
      );
      return id;
    },
    dismiss: (id) => {
      clearTimeout(timers.get(id));
      timers.delete(id);
      set((state) => ({ toasts: state.toasts.filter((toast) => toast.id !== id) }));
    },
  };
});

/** Shows a toast (it goes after `TOAST_DURATION_MS`, or when dismissed). Returns its id. */
export function showToast(message: string, tone: Toast["tone"] = "info", action?: ToastAction): number {
  return useToastsStore.getState().show(message, tone, action);
}
