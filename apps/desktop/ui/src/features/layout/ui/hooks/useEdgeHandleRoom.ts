import { useSyncExternalStore } from "react";
import { edgeHandleRoomNow, onEdgeHandleRoomChange } from "../stores/edgeHandles";

const total = () => {
  const { left, right } = edgeHandleRoomNow();
  return left + right;
};

/** Width the strips of the hidden side panels' handles take now, both edges together, in CSS pixels. */
export function useEdgeHandleRoom(): number {
  return useSyncExternalStore(onEdgeHandleRoomChange, total);
}
