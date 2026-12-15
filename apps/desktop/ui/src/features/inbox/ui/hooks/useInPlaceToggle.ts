import { useState } from "react";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";

/**
 * Something that opens and closes inside a request. It moves the requests around it, so it starts
 * the list's pause: the next click lands on nothing that took its place.
 */
export function useInPlaceToggle(): [open: boolean, toggle: () => void] {
  const [open, setOpen] = useState(false);
  return [
    open,
    () => {
      useInboxStore.getState().pause();
      setOpen(!open);
    },
  ];
}
