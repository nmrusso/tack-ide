import { useLayoutEffect, useMemo, useRef } from "react";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { focusActiveSession } from "@/features/sessions";
import type { ReturnFocus } from "@/shared/hooks/useReturnFocus";

/**
 * Where the keyboard goes when the inbox closes (`Esc`, its close button, a click outside): to the
 * active session's terminal, however the inbox was opened (its shortcut, the status bar's counter, a
 * sidebar badge), never back to the button that opened it. With no active session, nothing takes it.
 * A choice that goes to a session (`forget`) leaves the keyboard to that session's terminal.
 */
export function useCloseToActiveSession(open: boolean): ReturnFocus {
  const forgotten = useRef(false);

  useLayoutEffect(() => {
    if (open) forgotten.current = false;
  }, [open]);

  return useMemo<ReturnFocus>(
    () => ({
      onCloseAutoFocus: (event) => {
        event.preventDefault();
        // A focus scope remounted while the inbox is open (StrictMode) fires this without a close.
        if (useInboxStore.getState().isOpen || forgotten.current) return;
        focusActiveSession();
      },
      forget: () => {
        forgotten.current = true;
      },
    }),
    [],
  );
}
